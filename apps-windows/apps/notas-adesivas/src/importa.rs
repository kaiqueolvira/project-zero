//! Trazer notas de fora: `plum.sqlite` (Notas Autoadesivas do Windows 10/11), `StickyNotes.snt`
//! (Windows 7) e a cópia de segurança deste app. A pessoa escolhe o arquivo; ele é copiado para uma
//! pasta temporária e só a cópia é lida.

use crate::sqlite::{Banco, Valor};
use crate::{N_CORES, Note};
use chrono::{DateTime, Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const MAX: u64 = 1024 * 1024 * 1024;

#[derive(Default)]
pub struct Vindas {
    pub notas: Vec<Note>,
    /// Conteúdo das imagens, pelo nome usado nas notas.
    pub imagens: HashMap<String, Vec<u8>>,
    pub avisos: Vec<String>,
}

/// Pasta temporária própria, apagada no fim.
struct Copia(PathBuf);

impl Copia {
    fn nova() -> Result<Copia, String> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("notas-importa-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&d).map_err(|e| format!("Não deu para criar a cópia temporária: {e}"))?;
        Ok(Copia(d))
    }
}

impl Drop for Copia {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Lê o arquivo escolhido, pelo conteúdo e não pela extensão.
pub fn abre(p: &Path) -> Result<Vindas, String> {
    let m = std::fs::metadata(p).map_err(|e| format!("Não deu para ler o arquivo: {e}"))?;
    if m.len() > MAX {
        return Err("O arquivo é grande demais para ser de notas.".into());
    }
    let mut ini = [0u8; 16];
    {
        use std::io::Read;
        let mut f = std::fs::File::open(p).map_err(|e| format!("Não deu para ler o arquivo: {e}"))?;
        let _ = f.read(&mut ini).map_err(|e| e.to_string())?;
    }
    if &ini == b"SQLite format 3\0" {
        plum(p)
    } else if ini.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        snt(p)
    } else if ini.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        backup(&std::fs::read(p).map_err(|e| e.to_string())?)
    } else {
        Err("Não reconheci este arquivo. Escolha plum.sqlite, um .snt ou uma cópia exportada por este app.".into())
    }
}

fn nota(text: String) -> Note {
    Note { text, updated: Local::now(), ..Note::nova(0, 0) }
}

// ------------------------------------------------------------ plum.sqlite

fn plum(p: &Path) -> Result<Vindas, String> {
    let c = Copia::nova()?;
    let alvo = c.0.join("plum.sqlite");
    let copia = |de: &Path, para: &Path| std::fs::copy(de, para).map(|_| ()).map_err(|e| format!("Não deu para copiar o arquivo: {e}"));
    copia(p, &alvo)?;
    let lado = |s: &str| PathBuf::from(format!("{}{s}", p.display()));
    let mut v = Vindas::default();
    if lado("-wal").exists() {
        copia(&lado("-wal"), &c.0.join("plum.sqlite-wal"))?;
    } else if std::fs::read(&alvo).ok().and_then(|b| b.get(18).copied()) == Some(2) {
        v.avisos.push("O arquivo plum.sqlite-wal não estava ao lado. Se o app original estava aberto quando você copiou, as últimas mudanças podem ter ficado de fora.".into());
    }
    let b = Banco::abre(&alvo)?;
    let cols = b.colunas("Note");
    if !cols.iter().any(|c| c == "Text") {
        return Err("O banco não tem a tabela de notas do Notas Autoadesivas.".into());
    }
    let tem = |n: &str| if cols.iter().any(|c| c == n) { n.to_string() } else { format!("NULL AS {n}") };
    let campos = ["Id", "Text", "Theme", "UpdatedAt", "IsAlwaysOnTop", "WindowPosition", "DeletedAt"].map(tem).join(", ");
    let mut ids = HashMap::new();
    for l in b.consulta(&format!("SELECT {campos} FROM Note"))? {
        // Nota já excluída lá não volta aqui.
        if l[6] != Valor::Nulo && l[6].num() != 0 {
            continue;
        }
        let mut n = nota(texto_plum(&l[1].txt()));
        n.color = tema(&l[2].txt());
        if let Some(q) = ticks(l[3].num()) {
            n.updated = q;
        }
        n.topo = l[4].num() == 1;
        n.size = tamanho(&l[5].txt());
        ids.insert(l[0].txt(), v.notas.len());
        v.notas.push(n);
    }
    // Imagens: o banco guarda só o caminho; os arquivos ficam ao lado dele.
    let cols = b.colunas("Media");
    if ["LocalFileRelativePath", "ParentId"].iter().all(|n| cols.iter().any(|c| c == n)) {
        let alt = if cols.iter().any(|c| c == "AltText") { "AltText" } else { "NULL" };
        let mut faltou = 0;
        for l in b.consulta(&format!("SELECT LocalFileRelativePath, ParentId, {alt} FROM Media"))? {
            let Some(&i) = ids.get(&l[1].txt()) else { continue };
            let rel = l[0].txt().replace('/', "\\");
            let rel = Path::new(rel.trim_start_matches('\\'));
            let dentro = rel.components().all(|c| matches!(c, std::path::Component::Normal(_)));
            let ext = extensao(rel);
            let dados = p.parent().filter(|_| dentro).zip(ext).and_then(|(d, e)| {
                let f = d.join(rel);
                (std::fs::metadata(&f).ok()?.len() < 100 * 1024 * 1024).then(|| std::fs::read(f).ok()).flatten().map(|b| (b, e))
            });
            match dados {
                Some((b, e)) => {
                    let nome = format!("importada{}.{e}", v.imagens.len());
                    if !l[2].txt().is_empty() {
                        v.notas[i].alts.insert(nome.clone(), l[2].txt());
                    }
                    v.notas[i].images.push(nome.clone());
                    v.imagens.insert(nome, b);
                }
                None => faltou += 1,
            }
        }
        if faltou > 0 {
            v.avisos.push(format!("{faltou} imagem(ns) não estava(m) ao lado do banco e ficou(aram) de fora. Para trazê-las, copie a pasta inteira do app original."));
        }
    }
    v.notas.retain(|n| !n.is_empty());
    Ok(v)
}

fn extensao(p: &Path) -> Option<String> {
    let e = p.extension()?.to_string_lossy().to_lowercase();
    ["png", "jpg", "jpeg", "gif", "bmp", "webp"].contains(&e.as_str()).then_some(e)
}

fn tema(t: &str) -> usize {
    match t.to_lowercase().as_str() {
        "green" => 1,
        "pink" => 2,
        "purple" => 3,
        "blue" => 4,
        "gray" | "grey" | "white" => 5,
        "charcoal" => 6,
        _ => 0,
    }
}

/// Data do .NET (100 ns desde o ano 1).
fn ticks(t: i64) -> Option<DateTime<Local>> {
    let s = (t - 621_355_968_000_000_000) / 10_000_000;
    (s > 0 && s < 7_000_000_000).then(|| Local.timestamp_opt(s, 0).single()).flatten()
}

/// `...Size=320,340...` → tamanho da janela.
fn tamanho(t: &str) -> Option<(f32, f32)> {
    let s = &t[t.find("Size=")? + 5..];
    let s = s.split([';', '&']).next()?;
    let (w, h) = s.split_once(',')?;
    let (w, h) = (w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?);
    ((200.0..4000.0).contains(&w) && (200.0..4000.0).contains(&h)).then_some((w, h))
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Est {
    b: bool,
    i: bool,
    u: bool,
    s: bool,
}

/// Junta trechos com estilo nas marcas deste app, sem deixar espaço encostado na marca.
fn marca(rs: &[(String, Est)]) -> String {
    let mut out = String::new();
    for (t, e) in rs {
        let miolo = t.trim();
        if miolo.is_empty() || *e == Est::default() {
            out.push_str(t);
            continue;
        }
        let a = &t[..t.len() - t.trim_start().len()];
        let z = &t[t.trim_end().len()..];
        let ms: Vec<&str> = [(e.u, "++"), (e.s, "~~"), (e.b, "**"), (e.i, "*")].iter().filter(|m| m.0).map(|m| m.1).collect();
        out.push_str(a);
        ms.iter().for_each(|m| out.push_str(m));
        out.push_str(miolo);
        ms.iter().rev().for_each(|m| out.push_str(m));
        out.push_str(z);
    }
    out
}

/// Texto do original: cada parágrafo começa com `\id=GUID`, e o estilo vem em `\b ... \b0`.
fn texto_plum(t: &str) -> String {
    let mut linhas = Vec::new();
    for l in t.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let mut l = l;
        let mut lista = false;
        if let Some(r) = l.strip_prefix("\\id=") {
            let f = r.find(|c: char| !(c.is_ascii_hexdigit() || c == '-')).unwrap_or(r.len());
            l = r[f..].strip_prefix(' ').unwrap_or(&r[f..]);
        }
        let mut rs: Vec<(String, Est)> = Vec::new();
        let mut e = Est::default();
        let mut poe = |c: char, e: Est| match rs.last_mut() {
            Some(u) if u.1 == e => u.0.push(c),
            _ => rs.push((c.to_string(), e)),
        };
        let mut k = 0;
        while let Some(c) = l[k..].chars().next() {
            if c != '\\' {
                poe(c, e);
                k += c.len_utf8();
                continue;
            }
            let r = &l[k + 1..];
            if let Some(x) = r.chars().next().filter(|x| "\\{}".contains(*x)) {
                poe(x, e);
                k += 2;
                continue;
            }
            let n = r.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(r.len());
            let d = r[n..].find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len() - n);
            let (nome, liga) = (&r[..n], &r[n..n + d] != "0");
            let conhece = match nome {
                "b" => (e.b = liga, true).1,
                "i" => (e.i = liga, true).1,
                "ul" => (e.u = liga, true).1,
                "ulnone" => (e.u = false, true).1,
                "strike" | "strikethrough" => (e.s = liga, true).1,
                "plain" => (e = Est::default(), true).1,
                "li" | "bullet" | "ls" => (lista = liga, true).1,
                "fi" | "pard" | "par" | "ltrch" | "rtlch" => true,
                _ => false,
            };
            if conhece {
                k += 1 + n + d;
                if l[k..].starts_with(' ') {
                    k += 1;
                }
            } else {
                // Barra que é do texto mesmo (um caminho, por exemplo).
                poe('\\', e);
                k += 1;
            }
        }
        let s = marca(&rs);
        linhas.push(if lista { format!("- {s}") } else { s });
    }
    linhas.join("\n").trim_end().to_string()
}

// ------------------------------------------------------------ .snt

fn snt(p: &Path) -> Result<Vindas, String> {
    use windows::Win32::System::Com::StructuredStorage::{IStorage, StgOpenStorage};
    use windows::Win32::System::Com::{STATSTG, STGM_READ, STGM_SHARE_DENY_WRITE, STGM_SHARE_EXCLUSIVE};
    use windows::core::{HSTRING, PCWSTR};
    let c = Copia::nova()?;
    let alvo = c.0.join("notas.snt");
    std::fs::copy(p, &alvo).map_err(|e| format!("Não deu para copiar o arquivo: {e}"))?;
    let mut v = Vindas::default();
    let mut ruins = 0;
    unsafe {
        let raiz: IStorage = StgOpenStorage(&HSTRING::from(alvo.as_path()), None, STGM_READ | STGM_SHARE_DENY_WRITE, None, 0).map_err(|e| format!("O arquivo .snt não abriu: {}", e.message()))?;
        let en = raiz.EnumElements(None, None, None).map_err(|e| e.message())?;
        loop {
            let mut s = [STATSTG::default()];
            let mut n = 0;
            if en.Next(&mut s, Some(&mut n)).is_err() || n == 0 {
                break;
            }
            let nome = HSTRING::from(s[0].pwcsName.to_string().unwrap_or_default());
            windows::Win32::System::Com::CoTaskMemFree(Some(s[0].pwcsName.0 as *const _));
            if s[0].r#type != 1 {
                continue;
            }
            // Dentro de cada nota, o fluxo "3" é o texto puro em UTF-16.
            let texto = (|| {
                let sub = raiz.OpenStorage(PCWSTR(nome.as_ptr()), None, STGM_READ | STGM_SHARE_EXCLUSIVE, std::ptr::null(), 0).ok()?;
                let f = sub.OpenStream(windows::core::w!("3"), None, STGM_READ | STGM_SHARE_EXCLUSIVE, 0).ok()?;
                let mut b = Vec::new();
                let mut buf = [0u8; 8192];
                loop {
                    let mut lidos = 0u32;
                    let _ = f.Read(buf.as_mut_ptr() as *mut _, buf.len() as u32, Some(&mut lidos));
                    if lidos == 0 || b.len() > 50 * 1024 * 1024 {
                        break;
                    }
                    b.extend_from_slice(&buf[..lidos as usize]);
                }
                let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
                Some(String::from_utf16_lossy(&u).replace("\r\n", "\n").replace('\r', "\n"))
            })();
            match texto {
                Some(t) if !t.trim().is_empty() => v.notas.push(nota(t.trim_end().to_string())),
                Some(_) => {}
                None => ruins += 1,
            }
        }
    }
    if ruins > 0 {
        v.avisos.push(format!("{ruins} nota(s) do arquivo não puderam ser lidas."));
    }
    v.avisos.push("Do formato antigo vem só o texto: a cor e o negrito não são lidos.".into());
    Ok(v)
}

// ------------------------------------------------------------ cópia deste app

#[derive(Serialize, Deserialize)]
struct Backup {
    formato: String,
    versao: u32,
    notas: Vec<Note>,
    #[serde(default)]
    imagens: HashMap<String, String>,
}

const FORMATO: &str = "notas-autoadesivas-limpo";

/// Tudo num arquivo só, com as imagens dentro. Devolve também quantas imagens faltaram.
pub fn exporta(notas: &[Note], pasta: &Path) -> Result<(Vec<u8>, usize), String> {
    let mut imagens = HashMap::new();
    let mut faltou = 0;
    for f in notas.iter().flat_map(|n| &n.images) {
        match std::fs::read(pasta.join(f)) {
            Ok(b) => {
                imagens.insert(f.clone(), para64(&b));
            }
            Err(_) => faltou += 1,
        }
    }
    let b = Backup { formato: FORMATO.into(), versao: 1, notas: notas.to_vec(), imagens };
    serde_json::to_vec(&b).map(|b| (b, faltou)).map_err(|e| e.to_string())
}

fn backup(b: &[u8]) -> Result<Vindas, String> {
    let b: Backup = serde_json::from_slice(b).map_err(|_| "O arquivo não é uma cópia das notas deste app, ou está estragado.")?;
    if b.formato != FORMATO {
        return Err("O arquivo não é uma cópia das notas deste app.".into());
    }
    let mut v = Vindas::default();
    for mut n in b.notas {
        n.color = n.color.min(N_CORES - 1);
        // Nome de imagem vindo de fora nunca vira caminho: aqui só valem nomes novos.
        for f in std::mem::take(&mut n.images) {
            let alt = n.alts.remove(&f);
            let Some((e, d)) = extensao(Path::new(&f)).zip(b.imagens.get(&f).and_then(|s| de64(s))) else {
                v.avisos.push("Uma imagem da cópia não pôde ser lida.".into());
                continue;
            };
            let nome = format!("importada{}.{e}", v.imagens.len());
            if let Some(a) = alt {
                n.alts.insert(nome.clone(), a);
            }
            n.images.push(nome.clone());
            v.imagens.insert(nome, d);
        }
        n.alts.retain(|k, _| n.images.contains(k));
        v.notas.push(n);
    }
    v.avisos.dedup();
    Ok(v)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn para64(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            s.push(if k <= c.len() { B64[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    s
}

fn de64(s: &str) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(s.len() / 4 * 3);
    let (mut n, mut k) = (0u32, 0);
    for c in s.trim_end_matches('=').bytes() {
        n = n << 6 | B64.iter().position(|x| *x == c)? as u32;
        k += 1;
        if k == 4 {
            v.extend_from_slice(&n.to_be_bytes()[1..]);
            (n, k) = (0, 0);
        }
    }
    match k {
        2 => v.push((n >> 4) as u8),
        3 => v.extend_from_slice(&((n >> 2) as u16).to_be_bytes()),
        1 => return None,
        _ => {}
    }
    Some(v)
}

#[cfg(test)]
mod testes {
    use super::*;

    struct Pasta(PathBuf);
    impl Pasta {
        fn nova(n: &str) -> Pasta {
            let d = std::env::temp_dir().join(format!("notas-teste-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            Pasta(d)
        }
    }
    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn base64_vai_e_volta() {
        assert_eq!(para64(b"Man"), "TWFu");
        assert_eq!(para64(b"Ma"), "TWE=");
        for n in 0..20u8 {
            let b: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37)).collect();
            assert_eq!(de64(&para64(&b)).unwrap(), b);
        }
        assert!(de64("a?").is_none());
    }

    #[test]
    fn texto_do_original() {
        let t = "\\id=0a1b2c3d-1111-2222-3333-444455556666 Lista \\b de compras\\b0  hoje\n\\id=0a1b2c3d-1111-2222-3333-444455556667 \\i pão \\i0\\ul ovos\\ul0\n\\id=0a1b2c3d-1111-2222-3333-444455556668 C:\\\\pasta\\nome";
        assert_eq!(texto_plum(t), "Lista **de compras** hoje\n*pão* ++ovos++\nC:\\pasta\\nome");
        assert_eq!(texto_plum("sem marca"), "sem marca");
    }

    /// Banco inventado, criado aqui mesmo com as colunas do app original.
    #[test]
    fn le_plum_inventado() {
        let d = Pasta::nova("plum");
        let p = d.0.join("plum.sqlite");
        let b = Banco::cria(&p).unwrap();
        b.consulta("PRAGMA journal_mode=WAL").unwrap();
        b.consulta("CREATE TABLE Note (Text varchar, WindowPosition varchar, IsOpen integer, IsAlwaysOnTop integer, Theme varchar, Id varchar PRIMARY KEY, DeletedAt bigint, UpdatedAt bigint)").unwrap();
        b.consulta("CREATE TABLE Media (LocalFileRelativePath varchar, ParentId varchar, AltText varchar)").unwrap();
        b.consulta("INSERT INTO Note VALUES ('\\id=11111111-2222-3333-4444-555555555555 Olá \\b mundo\\b0', 'ManagedPosition=x;Size=320,340', 1, 1, 'Purple', 'a', NULL, 638000000000000000)").unwrap();
        b.consulta("INSERT INTO Note VALUES ('apagada', '', 0, 0, 'Blue', 'b', 638000000000000000, 638000000000000000)").unwrap();
        b.consulta("INSERT INTO Media VALUES ('media\\\\f.png', 'a', 'um gato'), ('..\\\\fora.png', 'a', '')").unwrap();
        std::fs::create_dir_all(d.0.join("media")).unwrap();
        std::fs::write(d.0.join("media").join("f.png"), b"png").unwrap();
        // Com o banco ainda aberto, as linhas estão no -wal: têm de vir.
        assert!(d.0.join("plum.sqlite-wal").exists());
        let v = abre(&p).unwrap();
        assert_eq!(v.notas.len(), 1);
        let n = &v.notas[0];
        assert_eq!((n.text.as_str(), n.color, n.topo, n.size), ("Olá **mundo**", 3, true, Some((320.0, 340.0))));
        assert_eq!(n.updated.with_timezone(&chrono::Utc).format("%Y-%m-%d").to_string(), "2022-09-28");
        assert_eq!((n.images.len(), v.imagens[&n.images[0]].as_slice(), n.alts[&n.images[0]].as_str()), (1, &b"png"[..], "um gato"));
        assert!(v.avisos.iter().any(|a| a.contains("1 imagem")));
        // Só o arquivo principal, sem o -wal ao lado: avisa.
        let so = d.0.join("so.sqlite");
        b.consulta("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
        std::fs::copy(&p, &so).unwrap();
        let v = abre(&so).unwrap();
        assert_eq!(v.notas.len(), 1);
        assert!(v.avisos.iter().any(|a| a.contains("-wal")));
        drop(b);
        // Um banco qualquer é recusado com explicação.
        let q = d.0.join("outro.sqlite");
        Banco::cria(&q).unwrap().consulta("CREATE TABLE x (y)").unwrap();
        assert!(abre(&q).is_err());
    }

    /// Arquivo .snt inventado, gravado aqui no mesmo formato composto.
    #[test]
    fn le_snt_inventado() {
        use windows::Win32::System::Com::StructuredStorage::StgCreateDocfile;
        use windows::Win32::System::Com::{STGM_CREATE, STGM_READWRITE, STGM_SHARE_EXCLUSIVE, STGM_WRITE};
        use windows::core::{HSTRING, w};
        let d = Pasta::nova("snt");
        let p = d.0.join("StickyNotes.snt");
        unsafe {
            let modo = STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE;
            let r = StgCreateDocfile(&HSTRING::from(p.as_path()), modo, None).unwrap();
            for (n, t) in [("aaaa-1", "Primeira nota\r\nação"), ("bbbb-2", "Segunda")] {
                let s = r.CreateStorage(&HSTRING::from(n), modo, 0, 0).unwrap();
                let f = s.CreateStream(w!("3"), STGM_CREATE | STGM_WRITE | STGM_SHARE_EXCLUSIVE, 0, 0).unwrap();
                let b: Vec<u8> = t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
                f.Write(b.as_ptr() as *const _, b.len() as u32, None).unwrap();
            }
        }
        let v = abre(&p).unwrap();
        let mut t: Vec<_> = v.notas.iter().map(|n| n.text.as_str()).collect();
        t.sort();
        assert_eq!(t, ["Primeira nota\nação", "Segunda"]);
    }

    #[test]
    fn copia_de_seguranca() {
        let d = Pasta::nova("bk");
        std::fs::write(d.0.join("nota1-5.png"), [1, 2, 3, 4]).unwrap();
        let mut n = nota("**oi**".into());
        n.images = vec!["nota1-5.png".into(), "sumiu.png".into()];
        n.alts.insert("nota1-5.png".into(), "desc".into());
        n.color = 7;
        let (b, faltou) = exporta(&[n], &d.0).unwrap();
        assert_eq!(faltou, 1);
        let p = d.0.join("x.json");
        std::fs::write(&p, &b).unwrap();
        let v = abre(&p).unwrap();
        assert_eq!((v.notas[0].text.as_str(), v.notas[0].color, v.notas[0].images.len()), ("**oi**", 7, 1));
        assert_eq!(v.imagens[&v.notas[0].images[0]], [1, 2, 3, 4]);
        assert_eq!(v.notas[0].alts[&v.notas[0].images[0]], "desc");
        assert!(abre(&d.0.join("nota1-5.png")).is_err());
        std::fs::write(&p, "{\"formato\":\"x\"}").unwrap();
        assert!(abre(&p).is_err());
    }
}
