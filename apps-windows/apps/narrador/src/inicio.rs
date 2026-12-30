//! "Abrir depois de entrar no Windows": um valor em HKCU\...\Run, escrito só quando a pessoa pede.

use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR, w};

const CHAVE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const VALOR: PCWSTR = w!("AppsLimpos Narrador");

pub fn ligado() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, CHAVE, VALOR, RRF_RT_REG_SZ, None, None, None).is_ok() }
}

pub fn definir(sim: bool) -> Result<(), String> {
    if fluent::em_teste() || cfg!(test) {
        return Err("em teste, a inicialização do Windows não é mudada".into());
    }
    unsafe {
        if sim {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let v = HSTRING::from(format!("\"{}\"", exe.display()));
            let bytes = (v.len() as u32 + 1) * 2;
            RegSetKeyValueW(HKEY_CURRENT_USER, CHAVE, VALOR, REG_SZ.0, Some(v.as_ptr() as *const _), bytes)
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, CHAVE, VALOR)
        }
        .ok()
        .map_err(|e| e.message())
    }
}
