//! O que fala com o Windows fora do desenho: diálogos, área de transferência, navegador e
//! impressora. É aqui que ficam as travas do modo de teste.

use crate::folha::endereco_aceito;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, WM_DROPFILES};
use windows::core::{HSTRING, w};

/// Nada no computador pode mudar: aberto pelo `palco` ou rodando os testes.
pub fn protegido() -> bool {
    cfg!(test) || fluent::em_teste()
}
fn de_teste(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// `None` = a pessoa cancelou.
pub fn escolhe_abrir(w: &slint::Window) -> Option<PathBuf> {
    if protegido() {
        return de_teste("LEITOR_TESTE_ABRIR");
    }
    rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Abrir documento")
        .add_filter("Documentos PDF e XPS", &["pdf", "xps", "oxps"])
        .add_filter("Todos os arquivos", &["*"])
        .pick_file()
}
pub fn escolhe_salvar(w: &slint::Window, atual: &Path) -> Option<PathBuf> {
    if protegido() {
        return de_teste("LEITOR_TESTE_SALVAR");
    }
    let ext = atual.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_else(|| "pdf".into());
    let nome = atual.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "documento".into());
    let mut d = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Salvar uma cópia").add_filter("Documento", &[ext.as_str()]).set_file_name(format!("{nome} - Cópia.{ext}"));
    if let Some(p) = atual.parent() {
        d = d.set_directory(p);
    }
    d.save_file()
}

pub fn copia(s: &str) -> Result<(), String> {
    if protegido() {
        // A área de transferência é do dono: em teste o texto vai para um arquivo do próprio app.
        if fluent::em_teste() && !cfg!(test) {
            let _ = std::fs::write(fluent::data_dir("leitor-pdf").join("copiado-em-teste.txt"), s);
        }
        return Ok(());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(s)).map_err(|e| format!("Não deu para copiar: {e}"))
}

/// Abre no navegador (ou no e-mail) um endereço que a pessoa já leu e confirmou.
pub fn abre_endereco(u: &str) -> Result<(), String> {
    // Conferido de novo: o que chega aqui vira comando para o Windows.
    let u = endereco_aceito(u).ok_or("Este tipo de endereço não é aberto.")?;
    if protegido() {
        return Ok(());
    }
    let r = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(u), None, None, SW_SHOWNORMAL) };
    if r.0 as usize > 32 { Ok(()) } else { Err("Nenhum programa deste computador abriu este endereço.".into()) }
}

/// Mostra o diálogo de impressão do Windows (impressora, cópias, papel). `Ok(None)` = cancelado;
/// senão, o HDC pronto para imprimir.
pub fn escolhe_impressora(w: &slint::Window) -> Result<Option<isize>, String> {
    if protegido() {
        return Err("No modo de teste nada é impresso.".into());
    }
    unsafe {
        let mut pd = PRINTDLGW {
            lStructSize: size_of::<PRINTDLGW>() as u32,
            hwndOwner: hwnd(w).unwrap_or_default(),
            Flags: PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS | PD_USEDEVMODECOPIESANDCOLLATE,
            nCopies: 1,
            ..Default::default()
        };
        let ok = PrintDlgW(&mut pd).as_bool();
        let r = if !ok {
            match CommDlgExtendedError().0 {
                0 => Ok(None),
                e => Err(format!("O diálogo de impressão falhou (código {e:#x}).")),
            }
        } else if pd.hDC.is_invalid() {
            Err("A impressora escolhida não pôde ser aberta.".into())
        } else {
            Ok(Some(pd.hDC.0 as isize))
        };
        if !pd.hDevMode.is_invalid() {
            let _ = GlobalFree(Some(pd.hDevMode));
        }
        if !pd.hDevNames.is_invalid() {
            let _ = GlobalFree(Some(pd.hDevNames));
        }
        r
    }
}

// ------------------------------------------------------------ arrastar para a janela

type Soltou = Box<dyn Fn(PathBuf)>;

/// Aceita um arquivo arrastado do Explorador. O Slint não repassa isso, então a janela recebe
/// `WM_DROPFILES` direto do Windows.
pub fn aceita_arquivos(w: &slint::Window, f: impl Fn(PathBuf) + 'static) {
    unsafe extern "system" fn trata(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _: usize, dado: usize) -> LRESULT {
        unsafe {
            if m == WM_DROPFILES {
                let drop = HDROP(wp.0 as *mut _);
                let n = DragQueryFileW(drop, 0, None);
                let mut b = vec![0u16; n as usize + 1];
                DragQueryFileW(drop, 0, Some(&mut b));
                DragFinish(drop);
                b.truncate(n as usize);
                if n > 0 {
                    use std::os::windows::ffi::OsStringExt;
                    let p = PathBuf::from(std::ffi::OsString::from_wide(&b));
                    slint::Timer::single_shot(std::time::Duration::ZERO, move || (*(dado as *const Soltou))(p));
                }
                return LRESULT(0);
            }
            DefSubclassProc(h, m, wp, lp)
        }
    }
    let Some(h) = hwnd(w) else { return };
    unsafe {
        // O winit registra o próprio alvo OLE, que ganharia do WM_DROPFILES e ignoraria o arquivo.
        let _ = RevokeDragDrop(h);
        // Vive até o processo acabar, como a janela.
        let f: &'static Soltou = Box::leak(Box::new(Box::new(f) as Soltou));
        let _ = SetWindowSubclass(h, Some(trata), 1, f as *const Soltou as usize);
        DragAcceptFiles(h, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nada_sai_do_app_nos_testes() {
        assert!(protegido() && copia("x").is_ok());
        assert!(abre_endereco("https://exemplo.org").is_ok());
        assert!(abre_endereco("file:///C:/Windows/notepad.exe").is_err());
        assert!(abre_endereco("C:\\Windows\\notepad.exe").is_err());
    }
}
