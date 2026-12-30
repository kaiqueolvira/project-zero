//! Gravar sem perder nada: sempre num arquivo ao lado e só no fim no lugar certo.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Storage::FileSystem::*;
use windows::core::{HSTRING, PCWSTR};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo {
    /// Só se o nome estiver livre.
    Novo,
    /// A pessoa (ou o próprio app, nos arquivos dele) quer trocar o que existe.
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

pub fn grava(p: &Path, b: &[u8], modo: Modo) -> Result<(), String> {
    grava_com(p, modo, |w| w.write_all(b).map_err(|e| erro_disco(&e)))
}

/// Como `grava`, mas quem chama escreve aos poucos.
pub fn grava_com(p: &Path, modo: Modo, f: impl FnOnce(&mut BufWriter<File>) -> Result<(), String>) -> Result<(), String> {
    static N: AtomicU32 = AtomicU32::new(0);
    let tmp = p.with_file_name(format!(".passos-{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let faz = || -> Result<(), String> {
        let arquivo = File::options().write(true).create_new(true).open(&tmp).map_err(|e| erro_disco(&e))?;
        let mut w = BufWriter::new(arquivo);
        f(&mut w)?;
        w.flush().and_then(|_| w.get_ref().sync_all()).map_err(|e| erro_disco(&e))?;
        drop(w);
        let (de, para) = (HSTRING::from(tmp.as_path()), HSTRING::from(p));
        unsafe {
            if modo == Modo::Troca && p.exists() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nunca_deixa_pela_metade() {
        let d = crate::teste::pasta("arq");
        let p = d.join("a.html");
        grava(&p, b"um", Modo::Novo).unwrap();
        assert!(grava(&p, b"dois", Modo::Novo).is_err());
        grava(&p, b"tres", Modo::Troca).unwrap();
        // Falhar no meio não estraga o que existia nem deixa resto.
        let r = grava_com(&p, Modo::Troca, |w| {
            w.write_all(b"metade").unwrap();
            Err("parou".into())
        });
        assert_eq!(r, Err("parou".into()));
        assert_eq!(std::fs::read(&p).unwrap(), b"tres");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
    }
}
