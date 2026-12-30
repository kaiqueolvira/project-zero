//! Informações da música (título, artista, capa...) e propriedades do arquivo.
//!
//! Gravar nunca mexe no original direto: a mudança é feita numa cópia ao lado, a cópia é
//! conferida (abre e tem a mesma duração) e só então ela toma o lugar do original, de uma vez.

use std::path::Path;

use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFile, TaggedFileExt};
use lofty::picture::{Picture, PictureType};
use lofty::prelude::*;
use lofty::tag::{ItemKey, Tag, TagType};
use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
use windows::core::{HSTRING, PCWSTR};

#[derive(Clone, Default, PartialEq, Debug)]
pub enum Capa {
    #[default]
    Manter,
    Tirar,
    Nova(Vec<u8>),
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Info {
    pub titulo: String,
    pub artista: String,
    pub artista_album: String,
    pub album: String,
    pub genero: String,
    pub ano: String,
    /// `3` ou `3/12`.
    pub faixa: String,
    pub capa: Capa,
}

fn etiqueta(tf: &TaggedFile) -> Option<&Tag> {
    tf.primary_tag().or_else(|| tf.first_tag())
}

pub fn ler(p: &Path) -> Result<(Info, Option<Vec<u8>>), String> {
    let tf = lofty::read_from_path(p).map_err(|_| "não dá para editar as informações deste tipo de arquivo".to_string())?;
    let mut i = Info::default();
    let mut capa = None;
    if let Some(t) = etiqueta(&tf) {
        let s = |k: &ItemKey| t.get_string(k).unwrap_or_default().trim().to_string();
        i.titulo = s(&ItemKey::TrackTitle);
        i.artista = s(&ItemKey::TrackArtist);
        i.artista_album = s(&ItemKey::AlbumArtist);
        i.album = s(&ItemKey::AlbumTitle);
        i.genero = t.genre().map(|g| g.trim().to_string()).unwrap_or_default();
        i.ano = t.year().map(|y| y.to_string()).unwrap_or_default();
        i.faixa = match (t.track(), t.track_total()) {
            (Some(a), Some(b)) if b > 0 => format!("{a}/{b}"),
            (Some(a), _) => a.to_string(),
            _ => String::new(),
        };
        let ps = t.pictures();
        capa = ps.iter().find(|p| p.pic_type() == PictureType::CoverFront).or_else(|| ps.first()).map(|p| p.data().to_vec());
    }
    Ok((i, capa))
}

/// Confere o que a pessoa digitou antes de gravar.
pub fn conferir(i: &Info) -> Result<(), String> {
    let n = |s: &str| s.trim().parse::<u32>().ok();
    if !i.ano.trim().is_empty() && !n(&i.ano).is_some_and(|a| (1000..=9999).contains(&a)) {
        return Err("O ano precisa ter quatro números, como 1998.".into());
    }
    if !i.faixa.trim().is_empty() && !i.faixa.splitn(2, '/').all(|p| n(p).is_some_and(|v| v < 1000)) {
        return Err("A faixa precisa ser um número, como 3 ou 3/12.".into());
    }
    if let Capa::Nova(b) = &i.capa {
        Picture::from_reader(&mut b.as_slice()).map_err(|_| "A capa precisa ser uma imagem JPEG ou PNG.".to_string())?;
    }
    Ok(())
}

fn aplicar(t: &mut Tag, i: &Info) -> Result<(), String> {
    let mut texto = |k: ItemKey, v: &str| {
        t.remove_key(&k);
        if !v.trim().is_empty() {
            t.insert_text(k, v.trim().to_string());
        }
    };
    texto(ItemKey::TrackTitle, &i.titulo);
    texto(ItemKey::TrackArtist, &i.artista);
    texto(ItemKey::AlbumArtist, &i.artista_album);
    texto(ItemKey::AlbumTitle, &i.album);
    texto(ItemKey::Genre, &i.genero);
    let ano = i.ano.trim().parse::<u32>().ok();
    if t.year() != ano {
        t.remove_key(&ItemKey::Year);
        t.remove_key(&ItemKey::RecordingDate);
        if let Some(a) = ano {
            t.set_year(a);
        }
    }
    let mut nums = i.faixa.split('/').map(|p| p.trim().parse::<u32>().ok());
    let (n, total) = (nums.next().flatten(), nums.next().flatten());
    if (t.track(), t.track_total()) != (n, total) {
        t.remove_key(&ItemKey::TrackNumber);
        t.remove_key(&ItemKey::TrackTotal);
        if let Some(n) = n {
            t.set_track(n);
        }
        if let Some(v) = total {
            t.set_track_total(v);
        }
    }
    let tirar = |t: &mut Tag| {
        if t.pictures().iter().any(|p| p.pic_type() == PictureType::CoverFront) {
            t.remove_picture_type(PictureType::CoverFront);
        } else if !t.pictures().is_empty() {
            t.remove_picture(0);
        }
    };
    match &i.capa {
        Capa::Manter => {}
        Capa::Tirar => tirar(t),
        Capa::Nova(b) => {
            let mut p = Picture::from_reader(&mut b.as_slice()).map_err(|e| e.to_string())?;
            p.set_pic_type(PictureType::CoverFront);
            tirar(t);
            t.push_picture(p);
        }
    }
    Ok(())
}

/// Grava no próprio arquivo. Só para arquivos nossos (cópia temporária, faixa recém-copiada).
pub fn gravar_direto(p: &Path, i: &Info) -> Result<(), String> {
    let mut tf = lofty::read_from_path(p).map_err(|e| e.to_string())?;
    let principal = tf.primary_tag_type();
    if tf.tag(principal).is_none() {
        // Só tinha uma etiqueta antiga (ID3v1, INFO): leva o que ela diz para a principal.
        let mut nova = tf.first_tag().cloned().unwrap_or_else(|| Tag::new(principal));
        nova.re_map(principal);
        tf.insert_tag(nova);
    }
    let tipos: Vec<TagType> = tf.tags().iter().map(|t| t.tag_type()).collect();
    for tp in tipos {
        if let Some(t) = tf.tag_mut(tp) {
            aplicar(t, i)?;
        }
    }
    tf.save_to_path(p, WriteOptions::default()).map_err(|e| e.to_string())
}

/// Troca as informações do arquivo sem risco para o original.
pub fn gravar(p: &Path, i: &Info) -> Result<(), String> {
    conferir(i)?;
    let meta = std::fs::metadata(p).map_err(|e| format!("Não deu para abrir o arquivo: {e}"))?;
    if meta.permissions().readonly() {
        return Err("O arquivo está marcado como somente leitura.".into());
    }
    let ext = p.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    let pasta = p.parent().ok_or("caminho sem pasta")?;
    let tmp = pasta.join(format!("~info-{}-{:08x}.{ext}", std::process::id(), fastrand::u32(..)));
    let r = (|| {
        std::fs::copy(p, &tmp).map_err(|e| format!("Não deu para criar a cópia de segurança: {e}"))?;
        let dur = |p: &Path| lofty::read_from_path(p).map(|t| t.properties().duration().as_secs_f64()).map_err(|e| e.to_string());
        let antes = dur(p)?;
        gravar_direto(&tmp, i)?;
        std::fs::File::options().write(true).open(&tmp).and_then(|f| f.sync_all()).map_err(|e| e.to_string())?;
        if (dur(&tmp)? - antes).abs() > 0.5 {
            return Err("A cópia não ficou igual ao original; nada foi mudado.".into());
        }
        let (lido, _) = ler(&tmp)?;
        if lido.titulo != i.titulo.trim() {
            return Err("As informações não puderam ser gravadas neste tipo de arquivo; nada foi mudado.".into());
        }
        trocar(p, &tmp)
    })();
    if tmp.exists() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

fn trocar(p: &Path, novo: &Path) -> Result<(), String> {
    // ReplaceFile mantém a data de criação e as permissões do original.
    let (a, b) = (HSTRING::from(p.as_os_str()), HSTRING::from(novo.as_os_str()));
    let r = unsafe { ReplaceFileW(&a, &b, PCWSTR::null(), REPLACE_FILE_FLAGS(0), None, None) };
    if r.is_ok() {
        return Ok(());
    }
    // Pastas de rede e pendrives podem não ter ReplaceFile: a troca por nome também é de uma vez.
    std::fs::rename(novo, p).map_err(|e| format!("O arquivo está em uso ou protegido; nada foi mudado ({e})."))
}

// ---------------------------------------------------------------- propriedades

pub fn tamanho(b: u64) -> String {
    let v = b as f64;
    let (n, u) = match b {
        0..=1023 => return format!("{b} bytes"),
        1024..=1_048_575 => (v / 1024.0, "KB"),
        1_048_576..=1_073_741_823 => (v / 1_048_576.0, "MB"),
        _ => (v / 1_073_741_824.0, "GB"),
    };
    format!("{n:.1} {u}").replace('.', ",")
}

pub fn propriedades(p: &Path, video: bool) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = Vec::new();
    let mut por = |a: &str, b: String| {
        if !b.is_empty() {
            v.push((a.into(), b));
        }
    };
    por("Arquivo", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    por("Pasta", p.parent().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    if let Ok(m) = std::fs::metadata(p) {
        let data = |t: std::io::Result<std::time::SystemTime>| t.ok().map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default();
        por("Tamanho", tamanho(m.len()));
        por("Criado em", data(m.created()));
        por("Modificado em", data(m.modified()));
    }
    if video {
        if let Ok(l) = crate::mf::detalhes_video(&p.to_string_lossy()) {
            for (a, b) in l {
                por(&a, b);
            }
        }
    } else if let Ok(tf) = lofty::read_from_path(p) {
        let pr = tf.properties();
        por("Duração", crate::library::fmt_time(pr.duration().as_secs_f64()));
        por("Formato", format!("{:?}", tf.file_type()));
        por("Taxa de bits", pr.audio_bitrate().map(|b| format!("{b} kbps")).unwrap_or_default());
        por("Amostragem", pr.sample_rate().map(|r| format!("{} Hz", r)).unwrap_or_default());
        por("Bits por amostra", pr.bit_depth().map(|b| b.to_string()).unwrap_or_default());
        por("Canais", pr.channels().map(|c| match c {
            1 => "mono".into(),
            2 => "estéreo".into(),
            n => n.to_string(),
        }).unwrap_or_default());
    }
    v
}

/// Nome livre para guardar uma imagem do vídeo: `Filme 00-12-34.png`.
pub fn nome_quadro(titulo: &str, secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{} {:02}-{:02}-{:02}.png", crate::cd::nome_arquivo(titulo), s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::seno;
    use crate::mf::{Formato, sintetico};

    fn amostras(p: &Path) -> Vec<crate::dsp::Quadro> {
        let mut s = crate::fonte::abrir(p).unwrap();
        let mut v = Vec::new();
        while s.ler(&mut v) {}
        v
    }

    fn png() -> Vec<u8> {
        let mut b = Vec::new();
        image::RgbImage::from_pixel(32, 32, image::Rgb([200, 30, 30])).write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        b
    }

    #[test]
    fn edita_sem_mexer_no_som() {
        let d = std::env::temp_dir().join(format!("mp-info-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for f in [Formato::Aac, Formato::Flac, Formato::Alac, Formato::Wav, Formato::Mp3] {
            let p = d.join(format!("{f:?}.{}", f.ext()));
            sintetico::som(&p, f, 44100, &seno(440.0, 44100, 1.0, 0.5)).unwrap();
            let som = amostras(&p);
            let i = Info {
                titulo: "Canção nº 1".into(),
                artista: "Zé & Cia".into(),
                artista_album: "Vários".into(),
                album: "Álbum".into(),
                genero: "MPB".into(),
                ano: "1998".into(),
                faixa: "3/12".into(),
                capa: Capa::Nova(png()),
            };
            gravar(&p, &i).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            let (l, capa) = ler(&p).unwrap();
            assert_eq!(l, Info { capa: Capa::Manter, ..i.clone() }, "{f:?}");
            assert_eq!(capa.as_deref(), Some(&png()[..]), "{f:?}");
            assert_eq!(amostras(&p), som, "{f:?}: o som tem de ficar idêntico");
            // Limpar campos e tirar a capa.
            gravar(&p, &Info { titulo: "Só título".into(), capa: Capa::Tirar, ..Default::default() }).unwrap();
            let (l, capa) = ler(&p).unwrap();
            assert_eq!((l, capa), (Info { titulo: "Só título".into(), ..Default::default() }, None), "{f:?}");
            assert_eq!(amostras(&p), som, "{f:?}");
        }
        // Falha: o original fica byte a byte igual e não sobra cópia.
        let p = d.join("Flac.flac");
        let antes = std::fs::read(&p).unwrap();
        let ruim = Info { titulo: "x".into(), capa: Capa::Nova(vec![1, 2, 3]), ..Default::default() };
        assert!(gravar(&p, &ruim).is_err());
        assert!(gravar(&p, &Info { ano: "98".into(), ..Default::default() }).is_err());
        assert!(gravar(&p, &Info { faixa: "a".into(), ..Default::default() }).is_err());
        let preso = std::fs::File::open(&p).unwrap();
        drop(preso);
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Outro programa com o arquivo aberto sem dividir: avisa e não muda nada.
            let _preso = std::fs::File::options().read(true).share_mode(1).open(&p).unwrap();
            assert!(gravar(&p, &Info { titulo: "y".into(), ..Default::default() }).is_err());
        }
        assert_eq!(std::fs::read(&p).unwrap(), antes);
        std::fs::write(d.join("lixo.mp3"), b"nada").unwrap();
        assert!(gravar(&d.join("lixo.mp3"), &Info::default()).is_err());
        assert_eq!(std::fs::read(d.join("lixo.mp3")).unwrap(), b"nada");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 6);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn textos() {
        assert_eq!(tamanho(1536), "1,5 KB");
        assert_eq!(nome_quadro("A: b", 3723.9), "A_ b 01-02-03.png");
    }
}
