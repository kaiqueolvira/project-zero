//! Leitor de EXIF (o suficiente para data, câmera, lente, exposição e GPS), sem confiar em nada
//! do arquivo: todo acesso é conferido e a quantidade de campos tem limite.

use chrono::NaiveDateTime;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exif {
    pub data: Option<NaiveDateTime>,
    pub marca: String,
    pub modelo: String,
    pub lente: String,
    pub programa: String,
    pub autor: String,
    pub descricao: String,
    /// Segundos de exposição.
    pub exposicao: Option<(u32, u32)>,
    pub abertura: Option<f64>,
    pub iso: Option<u32>,
    pub focal: Option<f64>,
    pub focal35: Option<u32>,
    pub compensacao: Option<f64>,
    pub flash: Option<bool>,
    /// Latitude, longitude (graus) e altitude (metros).
    pub gps: Option<(f64, f64)>,
    pub altitude: Option<f64>,
    pub orientacao: u8,
}

struct Tiff<'a> {
    b: &'a [u8],
    grande: bool,
}
#[derive(Clone, Copy)]
struct Campo {
    marca: u16,
    tipo: u16,
    n: usize,
    /// Onde os valores começam.
    pos: usize,
    /// Onde a entrada está no diretório.
    entrada: usize,
}

impl<'a> Tiff<'a> {
    fn novo(b: &'a [u8]) -> Option<Tiff<'a>> {
        let grande = match b.get(..4)? {
            b"II*\0" => false,
            b"MM\0*" => true,
            _ => return None,
        };
        Some(Tiff { b, grande })
    }
    fn u16(&self, i: usize) -> Option<u16> {
        let v = self.b.get(i..i.checked_add(2)?)?.try_into().ok()?;
        Some(if self.grande { u16::from_be_bytes(v) } else { u16::from_le_bytes(v) })
    }
    fn u32(&self, i: usize) -> Option<u32> {
        let v = self.b.get(i..i.checked_add(4)?)?.try_into().ok()?;
        Some(if self.grande { u32::from_be_bytes(v) } else { u32::from_le_bytes(v) })
    }
    fn campos(&self, ifd: usize) -> Vec<Campo> {
        let n = self.u16(ifd).unwrap_or(0).min(512) as usize;
        (0..n)
            .filter_map(|k| {
                let e = ifd.checked_add(2 + k * 12)?;
                let (marca, tipo, n) = (self.u16(e)?, self.u16(e + 2)?, self.u32(e + 4)? as usize);
                let tam = match tipo {
                    1 | 2 | 6 | 7 => 1,
                    3 | 8 => 2,
                    4 | 9 | 11 => 4,
                    5 | 10 | 12 => 8,
                    _ => return None,
                };
                let total = n.checked_mul(tam)?;
                let pos = if total <= 4 { e + 8 } else { self.u32(e + 8)? as usize };
                self.b.get(pos..pos.checked_add(total)?)?;
                Some(Campo { marca, tipo, n, pos, entrada: e })
            })
            .collect()
    }
    fn inteiro(&self, c: &Campo) -> Option<u32> {
        match c.tipo {
            _ if c.n == 0 => None,
            1 | 7 => self.b.get(c.pos).map(|v| *v as u32),
            3 => self.u16(c.pos).map(|v| v as u32),
            4 | 9 => self.u32(c.pos),
            _ => None,
        }
    }
    fn razao(&self, c: &Campo, k: usize) -> Option<(u32, u32)> {
        if !matches!(c.tipo, 5 | 10) || k >= c.n {
            return None;
        }
        Some((self.u32(c.pos + k * 8)?, self.u32(c.pos + k * 8 + 4)?))
    }
    fn real(&self, c: &Campo, k: usize) -> Option<f64> {
        let (a, b) = self.razao(c, k)?;
        let v = if c.tipo == 10 { a as i32 as f64 / b as i32 as f64 } else { a as f64 / b as f64 };
        v.is_finite().then_some(v)
    }
    fn texto(&self, c: &Campo) -> String {
        if c.tipo != 2 && c.tipo != 7 {
            return String::new();
        }
        let v = self.b.get(c.pos..c.pos + c.n.min(400)).unwrap_or_default();
        let v = v.split(|x| *x == 0).next().unwrap_or_default();
        String::from_utf8_lossy(v).chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string()
    }
}

/// "2024:07:15 18:30:05" (aceita também "-" e "/" entre os números).
fn data(s: &str) -> Option<NaiveDateTime> {
    let n: Vec<u32> = s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).take(6).map_while(|p| p.parse().ok()).collect();
    let g = |i: usize| n.get(i).copied();
    let d = chrono::NaiveDate::from_ymd_opt(g(0)? as i32, g(1)?, g(2)?)?;
    let ano = g(0)?;
    if !(1826..=2200).contains(&ano) {
        return None;
    }
    d.and_hms_opt(g(3).unwrap_or(0), g(4).unwrap_or(0), g(5).unwrap_or(0).min(59))
}

/// Interpreta o bloco EXIF (a partir de "II*\0" ou "MM\0*"; "Exif\0\0" na frente é tolerado).
pub fn le(b: &[u8]) -> Option<Exif> {
    let b = b.strip_prefix(b"Exif\0\0").unwrap_or(b);
    let t = Tiff::novo(b)?;
    let mut x = Exif { orientacao: 1, ..Default::default() };
    let (mut original, mut digital, mut mudada) = (None, None, None);
    let raiz = t.campos(t.u32(4)? as usize);
    let (mut sub, mut gps) = (None, None);
    for c in &raiz {
        match c.marca {
            0x010E => x.descricao = t.texto(c),
            0x010F => x.marca = t.texto(c),
            0x0110 => x.modelo = t.texto(c),
            0x0112 => x.orientacao = t.inteiro(c).filter(|v| (1..=8).contains(v)).unwrap_or(1) as u8,
            0x0131 => x.programa = t.texto(c),
            0x0132 => mudada = data(&t.texto(c)),
            0x013B => x.autor = t.texto(c),
            0x8769 => sub = t.inteiro(c),
            0x8825 => gps = t.inteiro(c),
            _ => {}
        }
    }
    let vale = |v: Option<f64>| v.filter(|v| *v > 0.);
    for c in sub.map(|s| t.campos(s as usize)).unwrap_or_default() {
        match c.marca {
            0x829A => x.exposicao = t.razao(&c, 0).filter(|(a, b)| *a > 0 && *b > 0),
            0x829D => x.abertura = vale(t.real(&c, 0)),
            0x8827 => x.iso = t.inteiro(&c).filter(|v| *v > 0),
            0x9003 => original = data(&t.texto(&c)),
            0x9004 => digital = data(&t.texto(&c)),
            0x9204 => x.compensacao = t.real(&c, 0),
            0x9209 => x.flash = t.inteiro(&c).map(|v| v & 1 == 1),
            0x920A => x.focal = vale(t.real(&c, 0)),
            0xA405 => x.focal35 = t.inteiro(&c).filter(|v| *v > 0),
            0xA434 => x.lente = t.texto(&c),
            _ => {}
        }
    }
    x.data = original.or(digital).or(mudada);
    let (mut ns, mut lo, mut lat, mut lon, mut abaixo) = (' ', ' ', None, None, false);
    for c in gps.map(|s| t.campos(s as usize)).unwrap_or_default() {
        let graus = || Some(t.real(&c, 0)? + t.real(&c, 1).unwrap_or(0.) / 60. + t.real(&c, 2).unwrap_or(0.) / 3600.);
        match c.marca {
            1 => ns = t.texto(&c).chars().next().unwrap_or(' '),
            2 => lat = graus(),
            3 => lo = t.texto(&c).chars().next().unwrap_or(' '),
            4 => lon = graus(),
            5 => abaixo = t.inteiro(&c) == Some(1),
            6 => x.altitude = t.real(&c, 0),
            _ => {}
        }
    }
    if abaixo {
        x.altitude = x.altitude.map(|a| -a);
    }
    if let (Some(a), Some(b)) = (lat, lon)
        && a.abs() <= 90.
        && b.abs() <= 180.
        && (a != 0. || b != 0.)
    {
        x.gps = Some((if ns == 'S' { -a } else { a }, if lo == 'W' { -b } else { b }));
    }
    Some(x)
}

/// TIFF com mais de uma página.
pub fn tem_mais_paginas(b: &[u8]) -> bool {
    let prox = || {
        let t = Tiff::novo(b)?;
        let ifd = t.u32(4)? as usize;
        t.u32(ifd.checked_add(2 + t.u16(ifd)? as usize * 12)?)
    };
    prox().is_some_and(|p| p != 0)
}

/// O bloco pronto para ir num arquivo novo: imagem já em pé, tamanho novo e sem a miniatura
/// antiga, que mostraria a foto de antes da edição.
pub fn para_gravar(b: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    let mut v = b.strip_prefix(b"Exif\0\0").unwrap_or(b).to_vec();
    let t = Tiff::novo(&v)?;
    let grande = t.grande;
    let ifd = t.u32(4)? as usize;
    let raiz = t.campos(ifd);
    let mut trocas: Vec<(usize, u32, bool)> = vec![];
    let mut anota = |c: &Campo, n: u32| {
        if c.n == 1 && matches!(c.tipo, 3 | 4) {
            trocas.push((c.pos, n, c.tipo == 3));
        }
    };
    for c in &raiz {
        match c.marca {
            0x0112 => anota(c, 1),
            0x0100 => anota(c, w),
            0x0101 => anota(c, h),
            0x8769 => {
                for s in t.campos(t.inteiro(c)? as usize) {
                    match s.marca {
                        0xA002 => anota(&s, w),
                        0xA003 => anota(&s, h),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    let prox = ifd.checked_add(2 + t.u16(ifd)? as usize * 12)?;
    for (p, n, curto) in trocas {
        if curto {
            let n = n.min(65535) as u16;
            v.get_mut(p..p + 2)?.copy_from_slice(&if grande { n.to_be_bytes() } else { n.to_le_bytes() });
        } else {
            v.get_mut(p..p + 4)?.copy_from_slice(&if grande { n.to_be_bytes() } else { n.to_le_bytes() });
        }
    }
    if let Some(q) = v.get_mut(prox..prox.checked_add(4)?) {
        q.fill(0);
    }
    Some(v)
}

/// Orientação EXIF depois de girar mais `quartos` × 90° no sentido horário.
pub fn orientacao_girada(de: u8, quartos: u8) -> u8 {
    // Cada volta de 90° no que se vê: 1→6→3→8 e, nas espelhadas, 2→7→4→5.
    let gira = |o: u8| match o {
        1 => 6,
        6 => 3,
        3 => 8,
        8 => 1,
        2 => 7,
        7 => 4,
        4 => 5,
        5 => 2,
        _ => 6,
    };
    (0..quartos % 4).fold(if (1..=8).contains(&de) { de } else { 1 }, |o, _| gira(o))
}

/// Gira um JPEG sem recomprimir: muda só a marca de orientação do EXIF (ou cria uma).
pub fn gira_jpeg(b: &[u8], quartos: u8) -> Option<Vec<u8>> {
    let (seg, _) = segmentos(b)?;
    if let Some((ini, tam)) = seg.iter().find_map(|(m, i, n)| (*m == 0xE1 && b.get(*i..*i + 6).is_some_and(|x| *x == *b"Exif\0\0")).then_some((*i, *n))) {
        let corpo = b.get(ini + 6..ini + tam)?;
        let t = Tiff::novo(corpo)?;
        let c = t.campos(t.u32(4)? as usize).into_iter().find(|c| c.marca == 0x0112 && c.tipo == 3 && c.n >= 1)?;
        let nova = orientacao_girada(t.inteiro(&c)? as u8, quartos) as u16;
        let p = ini + 6 + c.entrada + 8;
        let mut v = b.to_vec();
        v.get_mut(p..p + 2)?.copy_from_slice(&if t.grande { nova.to_be_bytes() } else { nova.to_le_bytes() });
        return Some(v);
    }
    // Sem EXIF: entra um bloco só com a orientação, logo depois do início.
    let mut e = b"Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    e.extend([orientacao_girada(1, quartos), 0, 0, 0, 0, 0, 0, 0]);
    let mut v = b[..2].to_vec();
    v.extend([0xFF, 0xE1]);
    v.extend(((e.len() + 2) as u16).to_be_bytes());
    v.extend(e);
    v.extend(&b[2..]);
    Some(v)
}

/// Segmentos do cabeçalho de um JPEG: (marca, início dos dados, tamanho dos dados). E o tamanho
/// da imagem, se o cabeçalho já passou por ele.
type Segmentos = (Vec<(u8, usize, usize)>, Option<(u32, u32)>);
fn segmentos(b: &[u8]) -> Option<Segmentos> {
    if b.get(..2)? != [0xFF, 0xD8] {
        return None;
    }
    let (mut v, mut tam, mut i) = (vec![], None, 2);
    while let Some(&[0xFF, m]) = b.get(i..i + 2) {
        if m == 0xFF {
            i += 1;
            continue;
        }
        if m == 0xD9 || m == 0xDA {
            break;
        }
        let Some(&[a, c]) = b.get(i + 2..i + 4) else { break };
        let n = u16::from_be_bytes([a, c]) as usize;
        if n < 2 {
            break;
        }
        if matches!(m, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF)
            && let Some(&[h1, h2, w1, w2]) = b.get(i + 5..i + 9)
        {
            tam = Some((u16::from_be_bytes([w1, w2]) as u32, u16::from_be_bytes([h1, h2]) as u32));
        }
        v.push((m, i + 4, n - 2));
        i += 2 + n;
    }
    Some((v, tam))
}

/// O que dá para saber só lendo o começo do arquivo, sem decodificar a imagem.
#[derive(Clone, Debug, Default)]
pub struct Cabecalho {
    pub exif: Option<Exif>,
    /// Já na orientação em que a foto aparece.
    pub tamanho: Option<(u32, u32)>,
}

pub fn cabecalho(p: &Path) -> Cabecalho {
    let mut b = vec![];
    let Ok(mut f) = std::fs::File::open(p) else { return Cabecalho::default() };
    if f.by_ref().take(256 * 1024).read_to_end(&mut b).is_err() {
        return Cabecalho::default();
    }
    let mut c = Cabecalho::default();
    if let Some((seg, tam)) = segmentos(&b) {
        c.exif = seg.iter().filter(|s| s.0 == 0xE1).find_map(|(_, i, n)| le(b.get(*i..(*i + *n).min(b.len()))?));
        c.tamanho = tam;
    } else {
        c.exif = acha(&b).and_then(le);
        // Diretórios de um TIFF podem estar no fim do arquivo; aí vale ler tudo, com limite.
        if c.exif.is_none() && Tiff::novo(&b).is_some() && f.metadata().is_ok_and(|m| m.len() < 64 << 20) && f.seek(SeekFrom::Start(0)).is_ok() {
            let mut tudo = vec![];
            if f.read_to_end(&mut tudo).is_ok() {
                c.exif = le(&tudo);
            }
        }
    }
    if c.tamanho.is_none() {
        c.tamanho = image::ImageReader::open(p).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.into_dimensions().ok());
    }
    if c.exif.as_ref().is_some_and(|e| e.orientacao >= 5) {
        c.tamanho = c.tamanho.map(|(w, h)| (h, w));
    }
    c
}

/// Procura o bloco em formatos que o guardam dentro de outra coisa (PNG, WebP, HEIC, AVIF).
pub fn acha(b: &[u8]) -> Option<&[u8]> {
    if Tiff::novo(b).is_some() {
        return Some(b);
    }
    let i = b.windows(10).position(|j| j.starts_with(b"Exif\0\0II*\0") || j.starts_with(b"Exif\0\0MM\0*"));
    if let Some(i) = i {
        return Some(&b[i + 6..]);
    }
    // PNG (eXIf) e WebP (EXIF): o bloco vem logo depois do nome, com ou sem tamanho no meio.
    let i = b.windows(4).position(|j| j == b"eXIf" || j == b"EXIF")?;
    [4, 8].into_iter().filter_map(|k| b.get(i + k..)).find(|r| Tiff::novo(r).is_some())
}

/// "1/250 s", "0,8 s" ou "4 s".
pub fn exposicao_txt((a, b): (u32, u32)) -> String {
    let v = a as f64 / b.max(1) as f64;
    if v >= 1. {
        return format!("{} s", num(v, 1));
    }
    if v > 0.3 { format!("{} s", num(v, 1)) } else { format!("1/{} s", (1. / v).round()) }
}
/// Número com vírgula e sem zeros sobrando.
pub fn num(v: f64, casas: usize) -> String {
    let s = format!("{v:.casas$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    s.replace('.', ",")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::teste::pasta;

    enum V {
        T(&'static str),
        C(u16),
        L(u32),
        R(Vec<(u32, u32)>),
    }

    /// Monta um EXIF de verdade, nas duas ordens de bytes.
    pub fn monta(grande: bool, orientacao: u16, com_miniatura: bool) -> Vec<u8> {
        let b2 = |v: u16| if grande { v.to_be_bytes() } else { v.to_le_bytes() };
        let b4 = |v: u32| if grande { v.to_be_bytes() } else { v.to_le_bytes() };
        let diretorio = |ini: usize, campos: Vec<(u16, V)>, prox: u32| -> Vec<u8> {
            let mut dir = b2(campos.len() as u16).to_vec();
            let mut extra: Vec<u8> = vec![];
            let fim = ini + 2 + campos.len() * 12 + 4;
            for (m, v) in campos {
                let (tipo, n, dados) = match v {
                    V::T(s) => (2, s.len() + 1, [s.as_bytes(), &[0]].concat()),
                    V::C(x) => (3, 1, b2(x).to_vec()),
                    V::L(x) => (4, 1, b4(x).to_vec()),
                    V::R(r) => (5, r.len(), r.iter().flat_map(|(a, b)| [b4(*a), b4(*b)].concat()).collect()),
                };
                dir.extend(b2(m));
                dir.extend(b2(tipo));
                dir.extend(b4(n as u32));
                if dados.len() <= 4 {
                    dir.extend(&dados);
                    dir.resize(dir.len() + 4 - dados.len(), 0);
                } else {
                    dir.extend(b4((fim + extra.len()) as u32));
                    extra.extend(dados);
                }
            }
            dir.extend(b4(prox));
            dir.extend(extra);
            dir
        };
        let raiz = |s: u32, g: u32, p: u32| {
            vec![(0x010F, V::T("Fabricante")), (0x0110, V::T("Modelo X")), (0x0112, V::C(orientacao)), (0x0132, V::T("2025:01:02 03:04:05")), (0x8769, V::L(s)), (0x8825, V::L(g)), (0xFFFF, V::L(p))]
        };
        let sub = || {
            vec![
                (0x829A, V::R(vec![(1, 250)])),
                (0x829D, V::R(vec![(28, 10)])),
                (0x8827, V::C(400)),
                (0x9003, V::T("2024:07:15 18:30:05")),
                (0x920A, V::R(vec![(50, 1)])),
                (0xA002, V::L(4000)),
                (0xA003, V::L(3000)),
                (0xA434, V::T("Lente 50 mm f/1.8")),
            ]
        };
        let gps = || vec![(1, V::T("S")), (2, V::R(vec![(23, 1), (33, 1), (0, 1)])), (3, V::T("W")), (4, V::R(vec![(46, 1), (38, 1), (0, 1)])), (6, V::R(vec![(760, 1)]))];
        let n1 = diretorio(8, raiz(0, 0, 0), 0).len();
        let s = 8 + n1;
        let g = s + diretorio(s, sub(), 0).len();
        let m = g + diretorio(g, gps(), 0).len();
        let mut v = if grande { b"MM\0*".to_vec() } else { b"II*\0".to_vec() };
        v.extend(b4(8));
        v.extend(diretorio(8, raiz(s as u32, g as u32, 0), if com_miniatura { m as u32 } else { 0 }));
        v.extend(diretorio(s, sub(), 0));
        v.extend(diretorio(g, gps(), 0));
        if com_miniatura {
            v.extend(diretorio(m, vec![(0x0103, V::C(6))], 0));
        }
        v
    }

    #[test]
    fn le_os_campos_nas_duas_ordens() {
        for grande in [false, true] {
            let e = le(&monta(grande, 6, false)).unwrap();
            assert_eq!((e.marca.as_str(), e.modelo.as_str(), e.lente.as_str()), ("Fabricante", "Modelo X", "Lente 50 mm f/1.8"));
            assert_eq!(e.data.unwrap().to_string(), "2024-07-15 18:30:05", "vale a data em que a foto foi tirada");
            assert_eq!((e.exposicao, e.iso, e.focal, e.orientacao), (Some((1, 250)), Some(400), Some(50.), 6));
            assert!((e.abertura.unwrap() - 2.8).abs() < 1e-9);
            let (a, b) = e.gps.unwrap();
            assert!((a + 23.55).abs() < 1e-6 && (b + 46.6333).abs() < 1e-3, "{a} {b}");
            assert_eq!(e.altitude, Some(760.));
        }
    }

    #[test]
    fn exif_estragado_nao_derruba() {
        let b = monta(false, 1, true);
        for n in 0..b.len() {
            let _ = le(&b[..n]);
            let _ = para_gravar(&b[..n], 1, 1);
        }
        // bytes trocados por valores extremos em qualquer lugar
        for i in 0..b.len() {
            for x in [0, 0x7F, 0xFF] {
                let mut c = b.clone();
                c[i] = x;
                let _ = le(&c);
                let _ = para_gravar(&c, 1, 1);
            }
        }
        for s in ["", "0000:00:00 00:00:00", "2024:13:40 99:99:99", "    :  :     :  :  ", "99999999999:1:1"] {
            assert_eq!(data(s), None, "{s:?}");
        }
    }

    #[test]
    fn bloco_para_gravar_fica_em_pe_e_sem_miniatura() {
        for grande in [false, true] {
            let b = monta(grande, 8, true);
            let v = para_gravar(&b, 640, 480).unwrap();
            assert_eq!(v.len(), b.len());
            let e = le(&v).unwrap();
            assert_eq!((e.orientacao, e.lente.as_str()), (1, "Lente 50 mm f/1.8"));
            let t = Tiff::novo(&v).unwrap();
            let raiz = t.campos(8);
            let s = t.inteiro(raiz.iter().find(|c| c.marca == 0x8769).unwrap()).unwrap() as usize;
            let w = t.campos(s).into_iter().find(|c| c.marca == 0xA002).unwrap();
            assert_eq!(t.inteiro(&w), Some(640));
            assert_eq!(t.u32(8 + 2 + raiz.len() * 12), Some(0));
        }
    }

    #[test]
    fn girar_jpeg_sem_recomprimir() {
        use image::metadata::Orientation as O;
        // a tabela tem de bater com aplicar a orientação e depois girar
        let base = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(3, 2, |x, y| image::Rgb([x as u8 * 50, y as u8 * 90, 7])));
        for o in 1..=8u8 {
            for q in 0..4u8 {
                let mut a = base.clone();
                a.apply_orientation(O::from_exif(o).unwrap());
                for _ in 0..q {
                    a = a.rotate90();
                }
                let mut b = base.clone();
                b.apply_orientation(O::from_exif(orientacao_girada(o, q)).unwrap());
                assert_eq!(a.to_rgb8(), b.to_rgb8(), "{o} + {q}");
            }
        }
        let mut j = vec![];
        base.write_to(&mut std::io::Cursor::new(&mut j), image::ImageFormat::Jpeg).unwrap();
        let g = gira_jpeg(&j, 1).unwrap();
        assert_eq!(&g[g.len() - j.len() + 2..], &j[2..], "os dados da imagem não mudam");
        let d = pasta("girar");
        std::fs::write(d.join("g.jpg"), &g).unwrap();
        let c = cabecalho(&d.join("g.jpg"));
        assert_eq!((c.exif.unwrap().orientacao, c.tamanho), (6, Some((2, 3))));
        // girar de novo muda a marca que já existe
        let g2 = gira_jpeg(&g, 3).unwrap();
        assert_eq!(g2.len(), g.len());
        std::fs::write(d.join("g2.jpg"), &g2).unwrap();
        assert_eq!(cabecalho(&d.join("g2.jpg")).exif.unwrap().orientacao, 1);
        assert!(gira_jpeg(b"nada", 1).is_none());
    }

    #[test]
    fn textos() {
        assert_eq!(exposicao_txt((1, 250)), "1/250 s");
        assert_eq!(exposicao_txt((10, 2500)), "1/250 s");
        assert_eq!(exposicao_txt((8, 10)), "0,8 s");
        assert_eq!(exposicao_txt((4, 1)), "4 s");
        assert_eq!(num(2.80, 1), "2,8");
        assert_eq!(num(50., 1), "50");
        assert_eq!(num(100., 0), "100");
    }
}
