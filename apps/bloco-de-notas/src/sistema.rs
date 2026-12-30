//! O que fala com o Windows: diálogos de arquivo, área de transferência, arrastar do Explorer,
//! gravação segura, abrir link. É aqui que ficam as travas do modo de teste.

use crate::doc::Carimbo;
use fluent::em_teste;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::{REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW};
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, WM_DROPFILES};
use windows::core::{HSTRING, PCWSTR};

fn de_teste(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

pub fn escolhe_abrir(w: &slint::Window) -> Vec<PathBuf> {
    if em_teste() {
        return de_teste("BLOCO_TESTE_ABRIR").into_iter().collect();
    }
    rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Abrir")
        .add_filter("Documentos de texto", &["txt", "md", "log", "ini", "cfg", "json", "xml", "csv", "srt", "ass", "lrc", "lic"])
        .add_filter("Todos os arquivos", &["*"])
        .pick_files()
        .unwrap_or_default()
}

/// `None` = a pessoa cancelou.
pub fn escolhe_salvar(w: &slint::Window, nome: &str, pasta: Option<&Path>, md: bool) -> Option<PathBuf> {
    if em_teste() {
        return de_teste("BLOCO_TESTE_SALVAR");
    }
    let (t, m) = (("Documentos de texto", ["txt"]), ("Markdown", ["md"]));
    let (a, b) = if md { (m, t) } else { (t, m) };
    let mut d = rfd::FileDialog::new()
        .set_parent(&w.window_handle())
        .set_title("Salvar como")
        .set_file_name(nome)
        .add_filter(a.0, &a.1)
        .add_filter(b.0, &b.1)
        .add_filter("Todos os arquivos", &["*"]);
    if let Some(p) = pasta {
        d = d.set_directory(p);
    }
    d.save_file()
}

thread_local! {
    static COPIA: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn copia(s: &str) -> Result<(), String> {
    if em_teste() {
        COPIA.set(s.into());
        return Ok(());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(s)).map_err(|e| format!("Não deu para copiar: {e}"))
}

pub fn colado() -> Option<String> {
    if em_teste() {
        return Some(COPIA.with_borrow(|s| s.clone())).filter(|s| !s.is_empty());
    }
    arboard::Clipboard::new().ok()?.get_text().ok()
}

/// Abre um endereço no programa padrão. Só por clique da pessoa, e só http, https e mailto.
pub fn abre_link(u: &str) -> Result<(), String> {
    if !crate::md::link_seguro(u) {
        return Err("Por segurança, só abro endereços http, https e mailto.".into());
    }
    if em_teste() {
        return Err(format!("No modo de teste nada é aberto: {u}"));
    }
    let r = unsafe { ShellExecuteW(None, windows::core::w!("open"), &HSTRING::from(u), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if r.0 as usize > 32 { Ok(()) } else { Err("O Windows não conseguiu abrir o endereço.".into()) }
}

/// Outra janela do próprio app. No palco, só se o teste pedir.
pub fn nova_janela(args: &[&std::ffi::OsStr]) -> Result<(), String> {
    if em_teste() && std::env::var_os("BLOCO_TESTE_JANELA").is_none() {
        return Err("No modo de teste não abro outra janela.".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::process::Command::new(exe).arg("--nova-janela").args(args).spawn().map(|_| ()).map_err(|e| format!("Não deu para abrir outra janela: {e}"))
}

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

type Soltou = Box<dyn Fn(Vec<PathBuf>)>;

/// Aceita arquivos arrastados do Explorer. O Slint não repassa isso, então a janela recebe
/// `WM_DROPFILES` direto do Windows.
pub fn aceita_arquivos(w: &slint::Window, f: impl Fn(Vec<PathBuf>) + 'static) {
    unsafe extern "system" fn trata(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _: usize, dado: usize) -> LRESULT {
        unsafe {
            if m != WM_DROPFILES {
                return DefSubclassProc(h, m, wp, lp);
            }
            use std::os::windows::ffi::OsStringExt;
            let drop = HDROP(wp.0 as *mut _);
            let v: Vec<PathBuf> = (0..DragQueryFileW(drop, u32::MAX, None))
                .map(|i| {
                    let n = DragQueryFileW(drop, i, None) as usize;
                    let mut b = vec![0u16; n + 1];
                    DragQueryFileW(drop, i, Some(&mut b));
                    PathBuf::from(std::ffi::OsString::from_wide(&b[..n]))
                })
                .collect();
            DragFinish(drop);
            // Fora do tratamento da mensagem: abrir pode mostrar uma pergunta.
            slint::Timer::single_shot(std::time::Duration::ZERO, move || (*(dado as *const Soltou))(v));
            LRESULT(0)
        }
    }
    let Some(h) = hwnd(w) else { return };
    unsafe {
        // O winit registra o próprio alvo OLE, que ganharia do WM_DROPFILES e ignoraria o arquivo.
        let _ = RevokeDragDrop(h);
        // Vive até o processo acabar, como a janela.
        let f: Soltou = Box::new(f);
        let f: &'static Soltou = Box::leak(Box::new(f));
        let _ = SetWindowSubclass(h, Some(trata), 1, f as *const Soltou as usize);
        DragAcceptFiles(h, true);
    }
}

/// Grava sem risco de deixar o arquivo pela metade: escreve ao lado e troca. O `ReplaceFile`
/// mantém as permissões e os atributos. Sem direito de criar ao lado, grava por cima.
pub fn grava(p: &Path, b: &[u8]) -> std::io::Result<Carimbo> {
    // Atalho simbólico: troca o arquivo de verdade, não o atalho.
    let p = if p.exists() { &std::fs::canonicalize(p)? } else { p };
    if std::fs::metadata(p).is_ok_and(|m| m.permissions().readonly()) {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "o arquivo está marcado como somente leitura"));
    }
    let nome = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = p.with_file_name(format!("~{nome}.{}.tmp", std::process::id()));
    let ao_lado = std::fs::File::create_new(&tmp).and_then(|mut f| {
        use std::io::Write;
        f.write_all(b)?;
        f.sync_all()
    });
    let trocou = match ao_lado {
        Ok(()) if p.exists() => unsafe {
            ReplaceFileW(&HSTRING::from(p), &HSTRING::from(tmp.as_path()), PCWSTR::null(), REPLACEFILE_IGNORE_MERGE_ERRORS, None, None).is_ok()
        },
        Ok(()) => std::fs::rename(&tmp, p).is_ok(),
        Err(_) => false,
    };
    if !trocou {
        let _ = std::fs::remove_file(&tmp);
        std::fs::write(p, b)?;
    }
    Carimbo::de(p)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grava_e_troca() {
        let d = std::env::temp_dir().join(format!("bloco-grava-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a b.txt");
        let c1 = grava(&p, b"um").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"um");
        let c2 = grava(&p, b"dois!").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"dois!");
        assert_ne!(c1, c2);
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "não sobra temporário");
        let mut perm = std::fs::metadata(&p).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&p, perm.clone()).unwrap();
        assert!(grava(&p, b"x").is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"dois!");
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&p, perm).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }
}
