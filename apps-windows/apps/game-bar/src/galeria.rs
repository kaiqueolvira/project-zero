//! Fotos e gravações da pasta de capturas, da mais nova para a mais velha.

use crate::sistema::Figura;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub caminho: PathBuf,
    pub nome: String,
    pub video: bool,
    pub bytes: u64,
    pub quando: SystemTime,
}

/// Quantas aparecem; o resto está na pasta.
const QUANTAS: usize = 60;

/// É vídeo? `None` = não é captura.
fn tipo(p: &Path) -> Option<bool> {
    let n = p.file_name()?.to_str()?.to_lowercase();
    if n.contains(".parcial") {
        return None;
    }
    match p.extension()?.to_str()?.to_lowercase().as_str() {
        "mp4" => Some(true),
        "png" | "jpg" | "jpeg" => Some(false),
        _ => None,
    }
}

pub fn listar(pasta: &Path) -> Vec<Item> {
    let Ok(d) = std::fs::read_dir(pasta) else { return Vec::new() };
    let mut v: Vec<Item> = d
        .flatten()
        .filter_map(|e| {
            let caminho = e.path();
            let video = tipo(&caminho)?;
            let m = e.metadata().ok().filter(|m| m.is_file())?;
            let nome = caminho.file_stem()?.to_string_lossy().into_owned();
            Some(Item { video, nome, bytes: m.len(), quando: m.modified().ok()?, caminho })
        })
        .collect();
    v.sort_by(|a, b| b.quando.cmp(&a.quando).then_with(|| b.nome.cmp(&a.nome)));
    v.truncate(QUANTAS);
    v
}

pub fn detalhe(i: &Item) -> String {
    let d: chrono::DateTime<chrono::Local> = i.quando.into();
    format!("{} · {} · {}", if i.video { "Vídeo" } else { "Foto" }, crate::medidor::tamanho(i.bytes), d.format("%d/%m/%Y %H:%M"))
}

/// Miniatura. `None` = arquivo estragado ou grande demais; a lista mostra só o ícone.
pub fn miniatura(i: &Item) -> Option<Figura> {
    let img = if i.video {
        crate::video::probe(&i.caminho, 5_000_000).ok()?.frame?
    } else {
        if i.bytes > 80 << 20 {
            return None;
        }
        let mut r = image::ImageReader::open(&i.caminho).ok()?.with_guessed_format().ok()?;
        let mut l = image::Limits::default();
        l.max_alloc = Some(256 << 20);
        r.limits(l);
        r.decode().ok()?.to_rgba8()
    };
    let k = (208.0 / img.width().max(1) as f32).max(124.0 / img.height().max(1) as f32).min(1.0);
    let t = |v: u32| ((v as f32 * k) as u32).max(1);
    Some(Figura::de(image::imageops::thumbnail(&img, t(img.width()), t(img.height()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_capturas_e_as_novas_primeiro() {
        let d = std::env::temp_dir().join(format!("game-bar-galeria-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        crate::sistema::gravar_png(&crate::tela::jogo_de_ensaio(640, 360, 1), &d.join("velha.png")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        for n in ["nova.jpg", "nota.txt", "meio.parcial.mp4", "x.parcial"] {
            std::fs::write(d.join(n), b"nao e imagem").unwrap();
        }
        let v = listar(&d);
        assert_eq!(v.iter().map(|i| i.nome.as_str()).collect::<Vec<_>>(), ["nova", "velha"]);
        assert!(miniatura(&v[0]).is_none(), "estragada não derruba a lista");
        let m = miniatura(&v[1]).unwrap();
        assert_eq!((m.w, m.h), (220, 124));
        assert!(detalhe(&v[1]).starts_with("Foto · "));
        assert!(listar(&d.join("nao existe")).is_empty());
        let _ = std::fs::remove_dir_all(d);
    }
}
