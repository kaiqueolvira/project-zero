//! Ajustes, recentes e onde cada documento parou, em `%APPDATA%\AppsLimpos\leitor-pdf\ajustes.json`.
//! Senha nunca entra aqui.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Storage::FileSystem::*;
use windows::core::{HSTRING, PCWSTR};

const MAX_RECENTES: usize = 30;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Recente {
    pub caminho: PathBuf,
    /// Página (a partir de 0) e altura nela.
    pub pagina: usize,
    pub altura: f32,
    pub total: usize,
    /// 0 largura, 1 página inteira, 2 o zoom gravado.
    pub ajuste: u8,
    pub zoom: f32,
    pub dupla: bool,
    pub capa: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ajustes {
    pub recentes: Vec<Recente>,
    /// Guardar os recentes e onde parou.
    pub lembrar: bool,
    /// 0 fechado, 1 miniaturas, 2 sumário.
    pub painel: i32,
}
impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { recentes: vec![], lembrar: true, painel: 0 }
    }
}

fn mesmo(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

impl Ajustes {
    fn arquivo() -> PathBuf {
        fluent::data_dir("leitor-pdf").join("ajustes.json")
    }
    pub fn le() -> Ajustes {
        Self::le_de(&Self::arquivo())
    }
    pub fn le_de(p: &Path) -> Ajustes {
        let b = std::fs::read(p).ok();
        let a = b.as_ref().and_then(|b| serde_json::from_slice::<Ajustes>(b).ok());
        if let (Some(b), None) = (&b, &a) {
            // Estragado: guarda uma cópia antes de começar do zero.
            let _ = grava(&p.with_extension("estragado.json"), b);
        }
        let mut a = a.unwrap_or_default();
        a.recentes.truncate(MAX_RECENTES);
        a.painel = a.painel.clamp(0, 2);
        a
    }
    pub fn grava(&self) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        grava(&Self::arquivo(), &b)
    }
    pub fn acha(&self, p: &Path) -> Option<&Recente> {
        self.recentes.iter().find(|r| mesmo(&r.caminho, p))
    }
    /// Põe no topo da lista.
    pub fn poe(&mut self, r: Recente) {
        if !self.lembrar {
            return;
        }
        self.recentes.retain(|x| !mesmo(&x.caminho, &r.caminho));
        self.recentes.insert(0, r);
        self.recentes.truncate(MAX_RECENTES);
    }
    pub fn tira(&mut self, i: usize) {
        if i < self.recentes.len() {
            self.recentes.remove(i);
        }
    }
}

pub fn erro_disco(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "O arquivo ou a pasta não existe mais.".into(),
        std::io::ErrorKind::PermissionDenied => "Sem permissão para usar este arquivo (ele pode estar protegido ou em uso).".into(),
        std::io::ErrorKind::StorageFull => "O disco está cheio.".into(),
        _ => format!("Falha no disco: {e}"),
    }
}

/// Grava num arquivo ao lado e troca: se algo falhar, o que existia continua como estava.
pub fn grava(p: &Path, b: &[u8]) -> Result<(), String> {
    use std::io::Write;
    static N: AtomicU32 = AtomicU32::new(0);
    let tmp = p.with_file_name(format!(".leitor-{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let faz = || -> Result<(), String> {
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e| erro_disco(&e))?;
        f.write_all(b).and_then(|_| f.sync_all()).map_err(|e| erro_disco(&e))?;
        drop(f);
        let (de, para) = (HSTRING::from(tmp.as_path()), HSTRING::from(p));
        unsafe {
            if p.exists() {
                ReplaceFileW(&para, &de, PCWSTR::null(), REPLACEFILE_IGNORE_MERGE_ERRORS, None, None).map_err(|e| format!("O arquivo não foi trocado e ficou como estava: {}", e.message()))
            } else {
                MoveFileExW(&de, &para, MOVEFILE_WRITE_THROUGH).map_err(|e| e.message())
            }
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
    fn recentes_gravam_e_voltam() {
        let d = std::env::temp_dir().join(format!("leitor-teste-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("a.json");
        let mut a = Ajustes::default();
        for i in 0..40 {
            a.poe(Recente { caminho: format!("C:/x/{i}.pdf").into(), pagina: i, ..Default::default() });
        }
        a.poe(Recente { caminho: "c:/X/39.PDF".into(), pagina: 5, ..Default::default() });
        assert_eq!((a.recentes.len(), a.recentes[0].pagina, a.recentes[1].pagina), (30, 5, 38));
        grava(&f, &serde_json::to_vec(&a).unwrap()).unwrap();
        grava(&f, &serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(Ajustes::le_de(&f), a);
        assert_eq!(a.acha(Path::new("C:/x/39.pdf")).unwrap().pagina, 5);
        a.lembrar = false;
        a.poe(Recente { caminho: "novo".into(), ..Default::default() });
        assert!(a.acha(Path::new("novo")).is_none());
        // Arquivo antigo, sem campos, e arquivo estragado
        std::fs::write(&f, br#"{"recentes":[{"caminho":"a.pdf"}]}"#).unwrap();
        assert!(Ajustes::le_de(&f).lembrar);
        std::fs::write(&f, b"{").unwrap();
        assert_eq!(Ajustes::le_de(&f), Ajustes::default());
        assert!(d.join("a.estragado.json").exists());
        assert!(std::fs::read_dir(&d).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".tmp")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
