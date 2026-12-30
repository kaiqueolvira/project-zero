//! O que fica no disco (recentes e a conexão padrão) e as credenciais que o Windows guarda.

use crate::rdp::Arquivo;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use windows::Win32::Security::Credentials::*;
use windows::core::HSTRING;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recentes(pub Vec<Recente>);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recente {
    pub endereco: String,
    pub usuario: String,
}

const MAXIMO: usize = 12;

impl Recentes {
    pub fn usar(&mut self, endereco: &str, usuario: &str) {
        self.0.retain(|r| !r.endereco.eq_ignore_ascii_case(endereco));
        self.0.insert(0, Recente { endereco: endereco.into(), usuario: usuario.into() });
        self.0.truncate(MAXIMO);
    }

    fn arquivo() -> PathBuf {
        fluent::data_dir("area-remota").join("recentes.json")
    }

    pub fn ler() -> Recentes {
        std::fs::read(Self::arquivo()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn gravar(&self) -> Result<(), String> {
        gravar(&Self::arquivo(), &serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?)
    }
}

/// Grava ao lado e troca: queda de energia não deixa arquivo pela metade.
pub fn gravar(c: &Path, b: &[u8]) -> Result<(), String> {
    if let Some(p) = c.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let mut t = c.as_os_str().to_owned();
    t.push(".novo");
    std::fs::write(&t, b).and_then(|_| std::fs::rename(&t, c)).map_err(|e| {
        let _ = std::fs::remove_file(&t);
        e.to_string()
    })
}

fn padrao() -> PathBuf {
    fluent::data_dir("area-remota").join("padrao.rdp")
}

pub fn ler_padrao() -> Arquivo {
    std::fs::read(padrao()).ok().and_then(|b| Arquivo::ler(&b).ok()).unwrap_or_default()
}

pub fn gravar_padrao(a: &Arquivo) -> Result<(), String> {
    gravar(&padrao(), &a.gravar())
}

/// Usuário da credencial que o Windows guarda para este computador. A senha nunca é lida daqui.
pub fn credencial(computador: &str) -> Option<String> {
    if crate::travado() {
        return None;
    }
    let alvo = HSTRING::from(format!("TERMSRV/{computador}"));
    for tipo in [CRED_TYPE_GENERIC, CRED_TYPE_DOMAIN_PASSWORD] {
        unsafe {
            let mut p = std::ptr::null_mut();
            if CredReadW(&alvo, tipo, None, &mut p).is_ok() {
                let u = (*p).UserName;
                let nome = if u.is_null() { String::new() } else { u.to_string().unwrap_or_default() };
                CredFree(p as *const _);
                return Some(nome);
            }
        }
    }
    None
}

pub fn esquecer_credencial(computador: &str) -> Result<(), String> {
    if crate::travado() {
        return Err("Nos testes nada é apagado".into());
    }
    let alvo = HSTRING::from(format!("TERMSRV/{computador}"));
    let mut r = Err("não havia credencial guardada".to_string());
    for tipo in [CRED_TYPE_GENERIC, CRED_TYPE_DOMAIN_PASSWORD] {
        if unsafe { CredDeleteW(&alvo, tipo, None) }.is_ok() {
            r = Ok(());
        }
    }
    r
}

/// Letras das unidades deste computador.
pub fn letras() -> Vec<char> {
    if crate::travado() {
        return vec!['C', 'D'];
    }
    let m = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
    (0..26u8).filter(|i| m >> i & 1 == 1).map(|i| (b'A' + i) as char).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recentes_sem_repetir_e_com_limite() {
        let mut r = Recentes::default();
        for i in 0..20 {
            r.usar(&format!("pc{i}"), "ana");
        }
        r.usar("PC19", "bia");
        assert_eq!(r.0.len(), MAXIMO);
        assert_eq!((r.0[0].endereco.as_str(), r.0[0].usuario.as_str()), ("PC19", "bia"));
        assert_eq!(r.0[1].endereco, "pc18");
    }

    #[test]
    fn grava_por_troca() {
        let p = std::env::temp_dir().join(format!("area-remota-{}", std::process::id()));
        let c = p.join("a.rdp");
        gravar(&c, b"um").unwrap();
        gravar(&c, b"dois").unwrap();
        assert_eq!(std::fs::read(&c).unwrap(), b"dois");
        assert_eq!(std::fs::read_dir(&p).unwrap().count(), 1);
        std::fs::remove_dir_all(&p).unwrap();
    }

    #[test]
    fn em_teste_credenciais_ficam_quietas() {
        assert!(credencial("x").is_none() && esquecer_credencial("x").is_err());
    }
}
