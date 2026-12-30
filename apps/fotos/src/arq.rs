//! Arquivos: o que o app abre, nomes livres, renomear e gravar sem perder nada.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Storage::FileSystem::*;
use windows::core::{HSTRING, PCWSTR};

/// Lidas pelo próprio app.
pub const IMAGENS: [&str; 12] = ["jpg", "jpeg", "jpe", "jfif", "png", "bmp", "dib", "gif", "tif", "tiff", "webp", "ico"];
/// Lidas pelo Windows; quase todas pedem uma extensão da Microsoft Store.
pub const PELO_WINDOWS: [&str; 18] = [
    "heic", "heif", "hif", "avif", "jxl", "jxr", "wdp", "hdp", "dng", "cr2", "cr3", "nef", "arw", "orf", "rw2", "raf", "pef", "srw",
];
/// Aparecem na galeria e abrem no Media Player.
pub const VIDEOS: [&str; 14] = ["mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "3gp", "3g2", "mpg", "mpeg", "mts", "m2ts", "ogv"];

pub fn extensao(p: &Path) -> String {
    p.extension().map_or_else(String::new, |e| e.to_string_lossy().to_lowercase())
}
pub fn e_video(p: &Path) -> bool {
    VIDEOS.contains(&extensao(p).as_str())
}
pub fn e_imagem(p: &Path) -> bool {
    let e = extensao(p);
    IMAGENS.contains(&e.as_str()) || PELO_WINDOWS.contains(&e.as_str())
}
pub fn aceita(p: &Path) -> bool {
    e_imagem(p) || e_video(p)
}
pub fn nome(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}
pub fn radical(p: &Path) -> String {
    p.file_stem().map_or_else(|| "imagem".into(), |n| n.to_string_lossy().into_owned())
}

/// Compara nomes como o Explorer: "foto 9" vem antes de "foto 10".
pub fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering::Equal;
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut x, mut y) = (a.as_str(), b.as_str());
    let digitos = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    loop {
        let (Some(c), Some(d)) = (x.chars().next(), y.chars().next()) else { return x.len().cmp(&y.len()) };
        if c.is_ascii_digit() && d.is_ascii_digit() {
            let (n, m) = (digitos(x), digitos(y));
            let (u, v) = (x[..n].trim_start_matches('0'), y[..m].trim_start_matches('0'));
            let o = u.len().cmp(&v.len()).then(u.cmp(v)).then(n.cmp(&m));
            if o != Equal {
                return o;
            }
            (x, y) = (&x[n..], &y[m..]);
        } else {
            if c != d {
                return c.cmp(&d);
            }
            (x, y) = (&x[c.len_utf8()..], &y[d.len_utf8()..]);
        }
    }
}

/// O caminho pedido, ou o mesmo nome com "(2)", "(3)"... se ele já existir.
pub fn nome_livre(p: &Path) -> PathBuf {
    if !ocupado(p) {
        return p.to_path_buf();
    }
    let (r, e) = (radical(p), p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
    (2..).map(|n| p.with_file_name(format!("{r} ({n}){e}"))).find(|q| !ocupado(q)).unwrap_or_else(|| p.to_path_buf())
}
/// Sugestão para "Salvar uma cópia": "foto - Cópia.jpg", sem repetir um nome que já existe.
pub fn nome_de_copia(p: &Path, ext: &str) -> PathBuf {
    let r = radical(p);
    nome_livre(&p.with_file_name(format!("{r} - Cópia.{ext}")))
}
fn ocupado(p: &Path) -> bool {
    // Um erro que não seja "não existe" conta como ocupado: na dúvida, outro nome.
    !matches!(p.try_exists(), Ok(false))
}

/// Confere o nome digitado (sem a extensão).
pub fn nome_valido(n: &str) -> Result<(), String> {
    if n.trim().is_empty() {
        return Err("Digite um nome.".into());
    }
    if n.chars().any(|c| c.is_control() || r#"\/:*?"<>|"#.contains(c)) {
        return Err(r#"O nome não pode ter \ / : * ? " < > |"#.into());
    }
    if n.ends_with(['.', ' ']) || n.starts_with(' ') {
        return Err("O nome não pode começar com espaço nem terminar com espaço ou ponto.".into());
    }
    if n.encode_utf16().count() > 200 {
        return Err("O nome é comprido demais.".into());
    }
    let base = n.split('.').next().unwrap_or("").trim().to_uppercase();
    let numerado = |p: &str| base.strip_prefix(p).is_some_and(|r| r.len() == 1 && r.as_bytes()[0].is_ascii_digit());
    if ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) || numerado("COM") || numerado("LPT") {
        return Err(format!("“{n}” é um nome reservado do Windows."));
    }
    Ok(())
}

/// Troca o nome, mantendo a extensão. Nunca passa por cima de outro arquivo.
pub fn renomeia(p: &Path, novo: &str) -> Result<PathBuf, String> {
    nome_valido(novo)?;
    let e = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let q = p.with_file_name(format!("{novo}{e}"));
    if q == *p {
        return Ok(q);
    }
    // Sem a opção de substituir: se o nome existe, o próprio Windows recusa.
    match unsafe { MoveFileExW(&HSTRING::from(p), &HSTRING::from(q.as_path()), MOVE_FILE_FLAGS(0)) } {
        Ok(()) => Ok(q),
        Err(_) if q.exists() && !mesmo(p, &q) => Err("Já existe um arquivo com esse nome nesta pasta.".into()),
        Err(e) => Err(format!("Não deu para renomear: {}", e.message())),
    }
}

/// Os dois caminhos levam ao mesmo arquivo (maiúsculas e atalhos de caminho não enganam).
pub fn mesmo(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase(),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo {
    /// Só se o nome estiver livre.
    Novo,
    /// A pessoa confirmou que quer trocar o arquivo que existe.
    Troca,
}

pub fn erro_disco(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "O arquivo ou a pasta não existe mais.".into(),
        std::io::ErrorKind::PermissionDenied => "Sem permissão para gravar aqui (o arquivo pode ser só leitura ou estar em uso).".into(),
        std::io::ErrorKind::StorageFull => "O disco está cheio.".into(),
        _ => format!("Falha no disco: {e}"),
    }
}

/// Grava num arquivo ao lado e só no fim põe no lugar. Se algo falhar, o que existia continua.
pub fn grava(p: &Path, b: &[u8], modo: Modo) -> Result<(), String> {
    use std::io::Write;
    static N: AtomicU32 = AtomicU32::new(0);
    let tmp = p.with_file_name(format!(".fotos-{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let faz = || -> Result<(), String> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e| erro_disco(&e))?;
        f.write_all(b).and_then(|_| f.sync_all()).map_err(|e| erro_disco(&e))?;
        drop(f);
        let (de, para) = (HSTRING::from(tmp.as_path()), HSTRING::from(p));
        unsafe {
            if modo == Modo::Troca && p.exists() {
                // Mantém permissões, data de criação e atributos do original.
                return ReplaceFileW(&para, &de, PCWSTR::null(), REPLACEFILE_IGNORE_MERGE_ERRORS, None, None)
                    .map_err(|e| format!("Não deu para trocar o arquivo, e ele ficou como estava: {}", e.message()));
            }
            MoveFileExW(&de, &para, MOVEFILE_WRITE_THROUGH)
                .map_err(|e| if p.exists() { "Já existe um arquivo com esse nome.".into() } else { e.message() })
        }
    };
    let r = faz();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// Assinatura estável para a chave das miniaturas (FNV-1a de 64 bits).
pub fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3))
}

pub fn tamanho_txt(n: u64) -> String {
    let v = n as f64;
    let s = match n {
        0..1024 => return format!("{n} bytes"),
        1024..1_048_576 => format!("{:.0} KB", v / 1024.),
        1_048_576..1_073_741_824 => format!("{:.1} MB", v / 1_048_576.),
        _ => format!("{:.2} GB", v / 1_073_741_824.),
    };
    s.replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste::pasta;

    #[test]
    fn ordem_natural() {
        let mut v = ["Foto 10.jpg", "foto 9.jpg", "foto 010.jpg", "Álbum.png", "a2", "a10", "a"];
        v.sort_by(|a, b| natural(a, b));
        assert_eq!(v, ["a", "a2", "a10", "foto 9.jpg", "Foto 10.jpg", "foto 010.jpg", "Álbum.png"]);
    }

    #[test]
    fn conflito_de_nome_e_renomear() {
        let d = pasta("nomes");
        let p = d.join("praia.jpg");
        assert_eq!(nome_livre(&p), p);
        assert_eq!(nome_de_copia(&p, "jpg"), d.join("praia - Cópia.jpg"));
        std::fs::write(&p, b"1").unwrap();
        std::fs::write(d.join("praia - Cópia.jpg"), b"2").unwrap();
        std::fs::write(d.join("praia (2).jpg"), b"3").unwrap();
        assert_eq!(nome_livre(&p), d.join("praia (3).jpg"));
        assert_eq!(nome_de_copia(&p, "jpg"), d.join("praia - Cópia (2).jpg"));
        // renomear para um nome que existe não apaga nada
        assert!(renomeia(&p, "praia (2)").unwrap_err().contains("Já existe"));
        assert_eq!(std::fs::read(d.join("praia (2).jpg")).unwrap(), b"3");
        assert_eq!(renomeia(&p, "mar").unwrap(), d.join("mar.jpg"));
        assert!(!p.exists() && d.join("mar.jpg").exists());
        // só mudar maiúsculas vale
        assert_eq!(renomeia(&d.join("mar.jpg"), "MAR").unwrap(), d.join("MAR.jpg"));
        for ruim in ["", " ", "a/b", "a:b", "nul", "COM1", "fim.", "fim ", "nul.txt"] {
            assert!(nome_valido(ruim).is_err(), "{ruim:?}");
        }
        for bom in ["férias 2024", "com 1", "console", "a.b"] {
            assert!(nome_valido(bom).is_ok(), "{bom:?}");
        }
    }

    #[test]
    fn gravar_nunca_passa_por_cima_sem_pedir() {
        let d = pasta("gravar");
        let p = d.join("a.png");
        grava(&p, b"um", Modo::Novo).unwrap();
        assert!(grava(&p, b"dois", Modo::Novo).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"um");
        grava(&p, b"tres", Modo::Troca).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"tres");
        // arquivo aberto por outro programa: falha e o conteúdo fica
        use std::os::windows::fs::OpenOptionsExt;
        let preso = std::fs::OpenOptions::new().read(true).share_mode(1).open(&p).unwrap();
        assert!(grava(&p, b"quatro", Modo::Troca).is_err());
        drop(preso);
        assert_eq!(std::fs::read(&p).unwrap(), b"tres");
        // e nenhum temporário sobra
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        assert!(grava(&d.join("nao-existe").join("x.png"), b"", Modo::Novo).is_err());
    }

    #[test]
    fn tamanhos() {
        assert_eq!(tamanho_txt(10), "10 bytes");
        assert_eq!(tamanho_txt(1536), "2 KB");
        assert_eq!(tamanho_txt(3_670_016), "3,5 MB");
    }
}
