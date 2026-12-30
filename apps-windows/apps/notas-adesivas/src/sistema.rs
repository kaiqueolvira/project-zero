//! O que toca o Windows: seletores de arquivo, abrir no programa padrão, iniciar com o Windows e
//! achar o monitor. No modo de teste nada disso acontece.

use fluent::em_teste;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, POINT};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromPoint};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};

/// Em teste o caminho vem de uma variável de ambiente (ou de lugar nenhum).
fn de_teste(v: &str) -> Option<PathBuf> {
    std::env::var_os(v).map(PathBuf::from)
}

pub fn escolhe_imagem() -> Option<PathBuf> {
    if em_teste() {
        return de_teste("NOTAS_TESTE_IMAGEM");
    }
    rfd::FileDialog::new().set_title("Adicionar imagem").add_filter("Imagens", &["png", "jpg", "jpeg", "gif", "bmp", "webp"]).pick_file()
}

pub fn escolhe_importar() -> Option<PathBuf> {
    if em_teste() {
        return de_teste("NOTAS_TESTE_ABRIR");
    }
    rfd::FileDialog::new().set_title("Importar notas").add_filter("Notas", &["sqlite", "snt", "json"]).add_filter("Todos os arquivos", &["*"]).pick_file()
}

pub fn escolhe_salvar(titulo: &str, nome: &str, tipo: &str, ext: &str) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("NOTAS_TESTE_SALVAR");
    }
    rfd::FileDialog::new().set_title(titulo).set_file_name(nome).add_filter(tipo, &[ext]).save_file()
}

/// Copia texto, por escolha da pessoa.
pub fn copia(t: &str) -> Result<(), String> {
    if em_teste() {
        return Err("No modo de teste a área de transferência não é usada.".into());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(t)).map_err(|_| "Não deu para copiar.".into())
}

/// Abre um endereço (tel, mailto, http, https) ou o evento de calendário que o app escreveu.
pub fn abre(alvo: &str) -> Result<(), String> {
    if em_teste() {
        return Err(format!("No modo de teste nada é aberto: {alvo}"));
    }
    let r = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(alvo), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if r.0 as usize > 32 { Ok(()) } else { Err("Nenhum programa do Windows abriu isso.".into()) }
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NOME: PCWSTR = w!("NotasAutoadesivasLimpo");

fn comando() -> Option<String> {
    std::env::current_exe().ok().map(|e| format!("\"{}\" --inicio", e.display()))
}

/// O app abre com o Windows?
pub fn com_o_windows() -> bool {
    if em_teste() {
        return false;
    }
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NOME, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)) };
    r.is_ok()
}

/// Liga ou desliga, só quando a pessoa mexe na opção.
pub fn liga_com_o_windows(liga: bool) -> Result<(), String> {
    if em_teste() {
        return Err("No modo de teste o registro não é alterado.".into());
    }
    unsafe {
        let mut h = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, RUN, None, KEY_READ | KEY_SET_VALUE, &mut h).ok().map_err(|e| e.message())?;
        let r = if liga {
            let v: Vec<u8> = comando().ok_or("Não achei o caminho do app.")?.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            RegSetValueExW(h, NOME, None, REG_SZ, Some(&v))
        } else {
            let r = RegDeleteValueW(h, NOME);
            if r == ERROR_FILE_NOT_FOUND { Default::default() } else { r }
        };
        let _ = RegCloseKey(h);
        r.ok().map_err(|e| e.message())
    }
}

/// O ponto (em pixels) está em algum monitor? Uma nota guardada num monitor que saiu ficaria
/// fora da tela.
pub fn na_tela(x: i32, y: i32) -> bool {
    unsafe { !MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL).is_invalid() }
}

/// Grava ao lado e troca: o arquivo nunca fica pela metade.
pub fn grava(p: &Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = p.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(b)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, p).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
