//! O que fala com o Windows: achar programas, executar, ler o RunMRU e o autoinício.

use crate::comando::{self, Comando, Mundo};
use crate::sugestoes::Item;
use std::path::Path;
use windows::Win32::Foundation::{ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, HWND, WIN32_ERROR};
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PCWSTR, PWSTR};

const APP_PATHS: &str = r"Software\Microsoft\Windows\CurrentVersion\App Paths";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_MRU: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\RunMRU";
const VALOR_RUN: &str = "AppsLimpos Executar";
/// `DRIVE_REMOTE` (constante de `Win32_System_WindowsProgramming`).
const UNIDADE_DE_REDE: u32 = 4;

/// Computador de verdade. Só leituras, e nunca em caminhos de rede.
pub struct Pc;

impl Mundo for Pc {
    fn existe(&self, c: &str) -> bool {
        caminho_local(c) && Path::new(c).exists()
    }
    fn var(&self, n: &str) -> Option<String> {
        std::env::var(n).ok()
    }
}

/// `C:\...` numa unidade que não é de rede mapeada.
pub fn caminho_local(c: &str) -> bool {
    let b = c.as_bytes();
    if b.len() < 3 || !b[0].is_ascii_alphabetic() || b[1] != b':' || !matches!(b[2], b'\\' | b'/') {
        return false;
    }
    let raiz = HSTRING::from(format!("{}:\\", b[0] as char));
    unsafe { GetDriveTypeW(&raiz) != UNIDADE_DE_REDE }
}

pub fn listar(pasta: &str) -> Vec<Item> {
    if !caminho_local(pasta) {
        return Vec::new();
    }
    let Ok(d) = std::fs::read_dir(pasta) else { return Vec::new() };
    d.flatten()
        .map(|e| {
            let pasta = e.file_type().map(|t| t.is_dir() || (t.is_symlink() && e.path().is_dir())).unwrap_or(false);
            Item { nome: e.file_name().to_string_lossy().into_owned(), pasta }
        })
        .collect()
}

// ---------------------------------------------------------------- registro (leitura)

fn texto_reg(raiz: HKEY, chave: &str, valor: Option<&str>) -> Option<String> {
    let (c, v) = (HSTRING::from(chave), valor.map(HSTRING::from));
    let pv = v.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
    let tipos = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    unsafe {
        let mut n = 0u32;
        RegGetValueW(raiz, &c, pv, tipos, None, None, Some(&mut n)).ok().ok()?;
        let mut b = vec![0u16; n as usize / 2 + 1];
        let mut n = (b.len() * 2) as u32;
        RegGetValueW(raiz, &c, pv, tipos, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)).ok().ok()?;
        let fim = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        Some(String::from_utf16_lossy(&b[..fim]))
    }
}

fn subchaves(raiz: HKEY, chave: &str) -> Vec<String> {
    let mut v = Vec::new();
    unsafe {
        let mut h = HKEY::default();
        if RegOpenKeyExW(raiz, &HSTRING::from(chave), None, KEY_READ, &mut h).is_err() {
            return v;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            let mut n = b.len() as u32;
            if RegEnumKeyExW(h, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() {
                break;
            }
            v.push(String::from_utf16_lossy(&b[..n as usize]));
        }
        let _ = RegCloseKey(h);
    }
    v
}

// ---------------------------------------------------------------- achar programas

const EXTENSOES: [&str; 6] = [".com", ".exe", ".bat", ".cmd", ".msc", ".cpl"];

fn pastas_do_path() -> Vec<String> {
    let p = std::env::var("PATH").unwrap_or_default();
    p.split(';').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| caminho_local(&format!("{s}\\"))).collect()
}

/// Onde está o que vai abrir, para mostrar na barra de status antes do Enter.
/// `None` quando não achou; endereços e caminhos de rede voltam como estão.
pub fn localizar(c: &Comando) -> Option<String> {
    let a = &c.arquivo;
    if comando::de_rede(a) {
        return Some(a.clone());
    }
    if let Some(e) = comando::esquema(a) {
        if e.eq_ignore_ascii_case("shell") {
            return Some(a.clone());
        }
        // Esquema instalado (https, ms-settings, mailto...).
        return texto_reg(HKEY_CLASSES_ROOT, e, Some("URL Protocol")).map(|_| a.clone());
    }
    let com_ext = |base: &str| -> Option<String> {
        if Pc.existe(base) {
            return Some(base.to_string());
        }
        EXTENSOES.iter().map(|e| format!("{base}{e}")).find(|x| Pc.existe(x))
    };
    if a.contains('\\') || a.contains('/') {
        return com_ext(a);
    }
    for raiz in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for n in [a.clone(), format!("{a}.exe")] {
            if let Some(v) = texto_reg(raiz, &format!("{APP_PATHS}\\{n}"), None).filter(|v| !v.is_empty()) {
                return Some(comando::expandir(v.trim_matches('"'), &|n| Pc.var(n)));
            }
        }
    }
    let perfil = Pc.var("USERPROFILE").into_iter();
    perfil.chain(pastas_do_path()).find_map(|p| com_ext(&format!("{}\\{a}", p.trim_end_matches('\\'))))
}

/// Nomes executáveis do App Paths e do PATH, sem `.exe`, em ordem. Demora; rode fora da tela.
pub fn comandos() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for raiz in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        v.extend(subchaves(raiz, APP_PATHS));
    }
    for p in pastas_do_path() {
        v.extend(listar(&p).into_iter().filter(|i| !i.pasta).map(|i| i.nome));
    }
    let mut v: Vec<String> = v
        .into_iter()
        .filter(|n| EXTENSOES.iter().any(|e| n.to_ascii_lowercase().ends_with(e)))
        .map(|n| if n.to_ascii_lowercase().ends_with(".exe") { n[..n.len() - 4].to_string() } else { n })
        .collect();
    v.sort_by_key(|n| (n.len(), n.to_lowercase()));
    v.dedup_by_key(|n| n.to_lowercase());
    v
}

// ---------------------------------------------------------------- executar

#[derive(Debug, PartialEq, Eq)]
pub enum Falha {
    NaoEncontrado,
    /// A pessoa disse "Não" no Controle de Conta de Usuário.
    Cancelado,
    Outra(String),
}

/// ÚNICO ponto do app que abre outros programas. Em teste não abre nada: só diz se acharia.
pub fn executar(c: &Comando, admin: bool, dono: usize) -> Result<(), Falha> {
    if fluent::em_teste() {
        return localizar(c).map(|_| ()).ok_or(Falha::NaoEncontrado);
    }
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize};
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let arquivo = HSTRING::from(c.arquivo.as_str());
    let args = HSTRING::from(c.args.as_str());
    let pasta = HSTRING::from(Pc.var("USERPROFILE").unwrap_or_default());
    let verbo = HSTRING::from("runas");
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
        hwnd: HWND(dono as *mut _),
        lpVerb: if admin { PCWSTR(verbo.as_ptr()) } else { PCWSTR::null() },
        lpFile: PCWSTR(arquivo.as_ptr()),
        lpParameters: if c.args.is_empty() { PCWSTR::null() } else { PCWSTR(args.as_ptr()) },
        lpDirectory: PCWSTR(pasta.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    let r = unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok();
        let r = ShellExecuteExW(&mut i);
        if com {
            CoUninitialize();
        }
        r
    };
    r.map_err(|e| match WIN32_ERROR::from_error(&e) {
        Some(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => Falha::NaoEncontrado,
        Some(ERROR_CANCELLED) => Falha::Cancelado,
        _ => Falha::Outra(e.message()),
    })
}

/// Este processo já roda como administrador? (O que ele abrir também vai rodar.)
pub fn sou_admin() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

/// Relê as variáveis de ambiente da pessoa. No modo residente o processo vive muito tempo e o
/// PATH pode ter mudado desde que ele abriu.
pub fn renovar_ambiente() {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{TOKEN_DUPLICATE, TOKEN_QUERY};
    use windows::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock, SetEnvironmentVariableW};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    if fluent::em_teste() {
        return; // o palco troca APPDATA de propósito
    }
    unsafe {
        let mut t = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &mut t).is_err() {
            return;
        }
        let mut bloco = std::ptr::null_mut();
        if CreateEnvironmentBlock(&mut bloco, Some(t), false).is_ok() {
            let mut p = bloco as *const u16;
            while *p != 0 {
                let n = (0..).take_while(|i| *p.add(*i) != 0).count();
                let linha = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                // `=C:` e afins são internas do cmd.
                if let Some((k, v)) = linha.split_once('=').filter(|(k, _)| !k.is_empty()) {
                    let _ = SetEnvironmentVariableW(&HSTRING::from(k), &HSTRING::from(v));
                }
                p = p.add(n + 1);
            }
            let _ = DestroyEnvironmentBlock(bloco);
        }
        let _ = CloseHandle(t);
    }
}

// ---------------------------------------------------------------- RunMRU e autoinício

/// Histórico do Executar do Windows, só leitura e só quando a pessoa pede.
pub fn ler_run_mru() -> Vec<String> {
    if fluent::em_teste() {
        return ["cmd", "control", r"%windir%\Web", "exemplo-importado"].map(String::from).to_vec();
    }
    let lista = texto_reg(HKEY_CURRENT_USER, RUN_MRU, Some("MRUList")).unwrap_or_default();
    crate::historico::ordenar_mru(&lista, |c| texto_reg(HKEY_CURRENT_USER, RUN_MRU, Some(&c.to_string())))
}

/// Liga ou desliga a abertura (sem janela) ao entrar no Windows. Só a pedido da pessoa.
pub fn definir_autoinicio(ligar: bool) -> Result<(), String> {
    if fluent::em_teste() {
        return Ok(());
    }
    let (chave, valor) = (HSTRING::from(RUN), HSTRING::from(VALOR_RUN));
    unsafe {
        if ligar {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let linha: Vec<u16> = format!("\"{}\" --residente", exe.display()).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, &chave, &valor, REG_SZ.0, Some(linha.as_ptr() as *const _), (linha.len() * 2) as u32)
                .ok()
                .map_err(|e| e.message())
        } else {
            match RegDeleteKeyValueW(HKEY_CURRENT_USER, &chave, &valor) {
                ERROR_FILE_NOT_FOUND => Ok(()),
                r => r.ok().map_err(|e| e.message()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminhos_de_rede_nunca_sao_consultados() {
        assert!(!caminho_local(r"\\servidor\pasta"));
        assert!(!caminho_local("notepad"));
        assert!(!caminho_local("C:"));
        assert!(listar(r"\\servidor\pasta\").is_empty());
    }
}
