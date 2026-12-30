//! Arquivos: nomes livres, nomes válidos e gravar sem perder nada (temporário ao lado e troca).

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Storage::FileSystem::*;
use windows::core::{HSTRING, PCWSTR};

/// Um erro que não seja "não existe" conta como ocupado: na dúvida, outro nome.
pub fn ocupado(p: &Path) -> bool {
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
    if n.encode_utf16().count() > 180 {
        return Err("O nome é comprido demais.".into());
    }
    let base = n.split('.').next().unwrap_or("").trim().to_uppercase();
    let numerado = |p: &str| base.strip_prefix(p).is_some_and(|r| r.len() == 1 && r.as_bytes()[0].is_ascii_digit());
    if ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) || numerado("COM") || numerado("LPT") {
        return Err(format!("“{n}” é um nome reservado do Windows."));
    }
    Ok(())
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
        std::io::ErrorKind::PermissionDenied => "Sem permissão para gravar aqui (a pasta pode ser protegida ou o arquivo estar em uso).".into(),
        std::io::ErrorKind::StorageFull => "O disco está cheio.".into(),
        _ => format!("Falha no disco: {e}"),
    }
}

/// Arquivo sendo escrito ao lado do destino. Só `poe` o leva para o lugar; se for largado
/// antes disso, some sem deixar rastro.
pub struct Obra {
    tmp: PathBuf,
    pub destino: PathBuf,
    /// `None` depois de fechado.
    pub arq: Option<File>,
}

impl Obra {
    pub fn nova(destino: &Path) -> Result<Obra, String> {
        static N: AtomicU32 = AtomicU32::new(0);
        let tmp = destino.with_file_name(format!(".scanner-{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let arq = std::fs::OpenOptions::new().read(true).write(true).create_new(true).open(&tmp).map_err(|e| erro_disco(&e))?;
        Ok(Obra { tmp, destino: destino.to_path_buf(), arq: Some(arq) })
    }
    /// Garante que tudo chegou ao disco e fecha.
    pub fn fecha(&mut self) -> Result<(), String> {
        match self.arq.take() {
            Some(f) => f.sync_all().map_err(|e| erro_disco(&e)),
            None => Ok(()),
        }
    }
    pub fn poe(mut self, modo: Modo) -> Result<(), String> {
        self.fecha()?;
        let p = self.destino.as_path();
        let (de, para) = (HSTRING::from(self.tmp.as_path()), HSTRING::from(p));
        unsafe {
            if modo == Modo::Troca && p.exists() {
                return ReplaceFileW(&para, &de, PCWSTR::null(), REPLACEFILE_IGNORE_MERGE_ERRORS, None, None)
                    .map_err(|e| format!("Não deu para trocar “{}”, e ele ficou como estava: {}", nome(p), e.message()));
            }
            // Sem a opção de substituir: se o nome existe, o próprio Windows recusa.
            MoveFileExW(&de, &para, MOVEFILE_WRITE_THROUGH)
                .map_err(|e| if p.exists() { format!("Já existe um arquivo chamado “{}”.", nome(p)) } else { e.message() })
        }
    }
}
impl Drop for Obra {
    fn drop(&mut self) {
        self.arq = None;
        // Depois de `poe` dar certo o temporário já não existe.
        let _ = std::fs::remove_file(&self.tmp);
    }
}

pub fn nome(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}

pub fn grava(p: &Path, b: &[u8], modo: Modo) -> Result<(), String> {
    use std::io::Write;
    let mut o = Obra::nova(p)?;
    if let Some(f) = &mut o.arq {
        f.write_all(b).map_err(|e| erro_disco(&e))?;
    }
    o.poe(modo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste::pasta;

    #[test]
    fn nomes() {
        for ruim in ["", " ", "a/b", "a:b", "nul", "COM1", "fim.", "fim ", "nul.txt"] {
            assert!(nome_valido(ruim).is_err(), "{ruim:?}");
        }
        for bom in ["Contrato 2026", "com 1", "console", "a.b"] {
            assert!(nome_valido(bom).is_ok(), "{bom:?}");
        }
    }

    #[test]
    fn gravar_nunca_passa_por_cima_sem_pedir() {
        let d = pasta("gravar");
        let p = d.join("a.pdf");
        grava(&p, b"um", Modo::Novo).unwrap();
        assert!(grava(&p, b"dois", Modo::Novo).unwrap_err().contains("Já existe"));
        assert_eq!(std::fs::read(&p).unwrap(), b"um");
        grava(&p, b"tres", Modo::Troca).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"tres");
        // largar no meio não deixa nada
        drop(Obra::nova(&d.join("b.pdf")).unwrap());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        assert!(grava(&d.join("nao-existe").join("x"), b"", Modo::Novo).is_err());
    }
}
