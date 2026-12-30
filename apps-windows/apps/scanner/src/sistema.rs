//! O que fala com o Windows fora do scanner: pastas, seletor e Explorador. As travas do teste
//! ficam aqui.

use std::path::{Path, PathBuf};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::core::HSTRING;

/// Nada no computador pode mudar: aberto pelo `palco` ou rodando os testes.
pub fn protegido() -> bool {
    cfg!(test) || fluent::em_teste()
}

/// COM ligado nesta thread enquanto existir, em apartamento livre: o WIA chama de volta de outras
/// threads, e nenhuma delas tem fila de mensagens.
pub struct ComLivre(bool);
impl ComLivre {
    pub fn novo() -> ComLivre {
        ComLivre(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() })
    }
}
impl Drop for ComLivre {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// Onde sugerir salvar: Imagens\Digitalizações. A pasta só é criada ao salvar.
pub fn pasta_sugerida() -> PathBuf {
    if protegido() {
        return fluent_dados().join("salvos");
    }
    let imagens = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok().and_then(|p| {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        })
    };
    let base = imagens.filter(|s| !s.is_empty()).map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from));
    base.unwrap_or_else(std::env::temp_dir).join("Digitalizações")
}

/// Pasta de dados do app. Nos testes automáticos, uma temporária.
pub fn fluent_dados() -> PathBuf {
    if cfg!(test) {
        let p = std::env::temp_dir().join(format!("scanner-teste-{}", std::process::id())).join("dados");
        let _ = std::fs::create_dir_all(&p);
        return p;
    }
    fluent::data_dir("scanner")
}

/// `None` = a pessoa cancelou.
pub fn escolhe_pasta(w: &slint::Window, atual: &Path) -> Option<PathBuf> {
    if protegido() {
        return std::env::var_os("SCANNER_TESTE_PASTA").filter(|v| !v.is_empty()).map(PathBuf::from);
    }
    let mut d = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Onde salvar as digitalizações");
    if let Some(p) = atual.ancestors().find(|p| p.is_dir()) {
        d = d.set_directory(p);
    }
    d.pick_folder()
}

/// Mostra o arquivo selecionado no Explorador. Demora: chame fora da interface.
pub fn mostra_na_pasta(p: &Path) -> Result<(), String> {
    if !p.exists() {
        return Err("O arquivo não está mais neste lugar.".into());
    }
    if protegido() {
        return Ok(());
    }
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let mut id = std::ptr::null_mut();
        let r = SHParseDisplayName(&HSTRING::from(p), None, &mut id, 0, None).and_then(|_| SHOpenFolderAndSelectItems(id, None, 0));
        CoTaskMemFree(Some(id as *const _));
        if com {
            CoUninitialize();
        }
        r.map_err(|e| e.message())
    }
}
