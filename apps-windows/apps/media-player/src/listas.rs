//! Playlists em arquivo: lê .m3u, .m3u8, .wpl e .zpl; grava .m3u8 e .m3u.

use std::path::{Component, Path, PathBuf};

pub const LER: &[&str] = &["m3u8", "m3u", "wpl", "zpl"];

#[derive(Debug, PartialEq)]
pub struct Lida {
    pub nome: String,
    pub itens: Vec<PathBuf>,
    /// Endereços de internet e linhas que não são arquivo.
    pub ignorados: usize,
}

/// Resolve `..` e `.` sem olhar o disco.
fn simplificar(p: &Path) -> PathBuf {
    let mut o = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                o.pop();
            }
            Component::CurDir => {}
            c => o.push(c),
        }
    }
    o
}

fn porcento(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let h = (b[i] == b'%').then(|| s.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        match h {
            Some(v) => {
                o.push(v);
                i += 3;
            }
            None => {
                o.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(o).unwrap_or_else(|_| s.to_string())
}

fn resolver(s: &str, pasta: &Path) -> Option<PathBuf> {
    let s = s.trim().trim_matches('"');
    if s.is_empty() {
        return None;
    }
    let baixo = s.to_ascii_lowercase();
    if baixo.starts_with("file:") {
        let r = porcento(&s[5..]).replace('/', "\\");
        let r = r.strip_prefix(r"\\\").map(str::to_string).unwrap_or(r);
        return Some(simplificar(Path::new(&r)));
    }
    if baixo.contains("://") {
        return None;
    }
    let p = PathBuf::from(s.replace('/', "\\"));
    Some(simplificar(&if p.is_absolute() { p } else { pasta.join(p) }))
}

fn atributo<'a>(tag: &'a str, nome: &str) -> Option<&'a str> {
    let mut de = 0;
    while let Some(i) = tag[de..].find(nome) {
        let i = de + i;
        let r = tag[i + nome.len()..].trim_start();
        if tag[..i].ends_with(char::is_whitespace) {
            if let Some(r) = r.strip_prefix('=') {
                let r = r.trim_start();
                let q = r.chars().next().filter(|c| *c == '"' || *c == '\'')?;
                return r[1..].split(q).next();
            }
        }
        de = i + nome.len();
    }
    None
}

fn xml(s: &str) -> String {
    let mut o = String::new();
    let mut r = s;
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]);
        r = &r[i..];
        let Some(f) = r.find(';').filter(|f| *f < 12) else {
            o.push('&');
            r = &r[1..];
            continue;
        };
        let e = &r[1..f];
        let c = match e {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => e
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| e.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => o.push(c),
            None => o.push_str(&r[..=f]),
        }
        r = &r[f + 1..];
    }
    o.push_str(r);
    o
}

pub fn ler(texto: &str, arquivo: &Path) -> Lida {
    let pasta = arquivo.parent().unwrap_or(Path::new(""));
    let ext = arquivo.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let mut l = Lida { nome: arquivo.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), itens: Vec::new(), ignorados: 0 };
    let por = |l: &mut Lida, s: &str| match resolver(s, pasta) {
        Some(p) => l.itens.push(p),
        None => l.ignorados += 1,
    };
    if ext == "wpl" || ext == "zpl" {
        let baixo = texto.to_ascii_lowercase();
        if let Some((i, f)) = baixo.find("<title>").and_then(|i| Some((i + 7, i + baixo[i..].find("</title>")?))) {
            let n = xml(texto[i..f].trim());
            if !n.is_empty() {
                l.nome = n;
            }
        }
        let mut de = 0;
        while let Some(i) = baixo[de..].find("<media") {
            let i = de + i;
            let Some(f) = texto[i..].find('>') else { break };
            if let Some(s) = atributo(&texto[i..i + f], "src") {
                por(&mut l, &xml(s));
            }
            de = i + f;
        }
    } else {
        for linha in texto.lines().map(str::trim).filter(|s| !s.is_empty()) {
            if let Some(n) = linha.strip_prefix("#PLAYLIST:") {
                if !n.trim().is_empty() {
                    l.nome = n.trim().to_string();
                }
            } else if !linha.starts_with('#') {
                por(&mut l, linha);
            }
        }
    }
    l
}

pub fn ler_arquivo(p: &Path) -> Result<Lida, String> {
    if std::fs::metadata(p).map_err(|e| e.to_string())?.len() > 20_000_000 {
        return Err("o arquivo é grande demais para ser uma playlist".into());
    }
    let b = std::fs::read(p).map_err(|e| e.to_string())?;
    Ok(ler(&crate::legendas::decodificar(&b), p))
}

pub struct Item {
    pub caminho: String,
    pub titulo: String,
    pub segundos: f64,
}

/// Caminho relativo quando o arquivo está dentro da pasta da playlist (dá para mover junto).
fn relativo(p: &str, pasta: &Path) -> String {
    Path::new(p).strip_prefix(pasta).map(|r| r.to_string_lossy().into_owned()).unwrap_or_else(|_| p.to_string())
}

pub fn escrever(nome: &str, itens: &[Item], pasta: &Path) -> String {
    let uma = |s: &str| s.replace(['\r', '\n'], " ");
    let mut s = format!("#EXTM3U\r\n#PLAYLIST:{}\r\n", uma(nome));
    for i in itens {
        let seg = if i.segundos > 0.0 { i.segundos.round() as i64 } else { -1 };
        let r = relativo(&i.caminho, pasta);
        // Um nome que começa com # seria lido como comentário.
        let r = if r.starts_with('#') { format!(".\\{r}") } else { r };
        s.push_str(&format!("#EXTINF:{seg},{}\r\n{r}\r\n", uma(&i.titulo)));
    }
    s
}

pub fn gravar(destino: &Path, nome: &str, itens: &[Item]) -> Result<(), String> {
    let t = escrever(nome, itens, destino.parent().unwrap_or(Path::new("")));
    // UTF-8 com marca: o .m3u antigo não diz a codificação, e assim os acentos ficam certos.
    let b = [&[0xEF, 0xBB, 0xBF][..], t.as_bytes()].concat();
    crate::store::gravar_seguro(destino, &b).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam(l: &Lida) -> Vec<String> {
        l.itens.iter().map(|p| p.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn m3u() {
        let t = "#EXTM3U\n#PLAYLIST:Minha lista\n#EXTINF:123,A - B\nC:\\Musicas\\a.mp3\n..\\b c.flac\nsub/ç.ogg\nfile:///D:/x%20y.mp3\nhttp://radio.exemplo/ao-vivo\n\n";
        let l = ler(t, Path::new(r"C:\Listas\x.m3u8"));
        assert_eq!(l.nome, "Minha lista");
        assert_eq!(cam(&l), [r"C:\Musicas\a.mp3", r"C:\b c.flac", r"C:\Listas\sub\ç.ogg", r"D:\x y.mp3"]);
        assert_eq!(l.ignorados, 1);
    }

    #[test]
    fn wpl_e_zpl() {
        let t = r#"<?wpl version="1.0"?><smil><head><title>Rock &amp; Roll</title></head><body><seq>
<media src="..\Music\AC&apos;DC &#231;.mp3" tid="{1}"/><media tid="{2}" src='D:\b.wma'/></seq></body></smil>"#;
        let l = ler(t, Path::new(r"C:\Users\x\Playlists\r.wpl"));
        assert_eq!(l.nome, "Rock & Roll");
        assert_eq!(cam(&l), [r"C:\Users\x\Music\AC'DC ç.mp3", r"D:\b.wma"]);
        let z = r#"<?zpl version="2.0"?><smil><head><title></title></head><body><seq><media src="E:\m\1.mp3" albumTitle="src" trackArtist="B"/></seq></body></smil>"#;
        let l = ler(z, Path::new(r"C:\l\nome.zpl"));
        assert_eq!((l.nome.as_str(), cam(&l)), ("nome", vec![r"E:\m\1.mp3".to_string()]));
    }

    #[test]
    fn ida_e_volta() {
        let d = std::env::temp_dir().join(format!("mp-lista-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let dentro = d.join(r"sub\canção.mp3").to_string_lossy().into_owned();
        let sus = d.join("#1.mp3").to_string_lossy().into_owned();
        let it = |c: &str| Item { caminho: c.into(), titulo: "T\nx".into(), segundos: 61.4 };
        for e in ["m3u8", "m3u"] {
            let f = d.join(format!("l.{e}"));
            gravar(&f, "Nome é", &[it(&dentro), it(r"C:\fora\a.flac"), it(&sus)]).unwrap();
            let l = ler_arquivo(&f).unwrap();
            assert_eq!((l.nome.as_str(), l.ignorados), ("Nome é", 0));
            assert_eq!(cam(&l), [dentro.clone(), r"C:\fora\a.flac".into(), sus.clone()]);
        }
        assert!(std::fs::read_to_string(d.join("l.m3u")).unwrap().contains("#EXTINF:61,T x\r\nsub\\canção.mp3"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
