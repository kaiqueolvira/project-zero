//! O que fala com o Windows: diálogos, área de transferência, impressora, fontes e links.
//! As travas do modo de teste ficam aqui.

use crate::arq::Tipo;
use crate::modelo::Papel;
use crate::rico::Paginador;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::RevokeDragDrop;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, WM_DROPFILES};
use windows::core::{HSTRING, PCWSTR, w};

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

// ------------------------------------------------------------ diálogos (None = cancelou)

const TIPOS: [(&str, &[&str]); 4] =
    [("Rich Text (*.rtf)", &["rtf"]), ("Word (*.docx)", &["docx"]), ("OpenDocument (*.odt)", &["odt"]), ("Texto simples (*.txt)", &["txt"])];

pub fn escolhe_abrir(w: &slint::Window) -> Option<PathBuf> {
    if protegido() {
        return de_teste("WORDPAD_TESTE_ABRIR");
    }
    let mut d = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Abrir documento").add_filter("Documentos", &["rtf", "docx", "odt", "txt"]);
    for (n, e) in TIPOS {
        d = d.add_filter(n, e);
    }
    d.add_filter("Todos os arquivos", &["*"]).pick_file()
}
pub fn escolhe_salvar(w: &slint::Window, nome: &str, tipo: Tipo) -> Option<PathBuf> {
    let p = if protegido() {
        de_teste("WORDPAD_TESTE_SALVAR")?
    } else {
        let mut d = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Salvar documento").set_file_name(nome);
        // O tipo atual primeiro: é o que o Windows já deixa escolhido.
        let mut t = TIPOS;
        t.sort_by_key(|(_, e)| e[0] != tipo.ext());
        for (n, e) in t {
            d = d.add_filter(n, e);
        }
        d.save_file()?
    };
    Some(if Tipo::da_ext(&p).is_some() { p } else { PathBuf::from(format!("{}.{}", p.display(), tipo.ext())) })
}
pub fn escolhe_imagem(w: &slint::Window) -> Option<PathBuf> {
    if protegido() {
        return de_teste("WORDPAD_TESTE_IMAGEM");
    }
    rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Inserir figura").add_filter("Figuras", &["png", "jpg", "jpeg", "bmp", "gif"]).pick_file()
}

// ------------------------------------------------------------ área de transferência

pub enum Colado {
    Rtf(Vec<u8>),
    Texto(String),
    /// PNG.
    Imagem(Vec<u8>),
}

thread_local! {
    /// No teste, a área de transferência é só nossa.
    static NOSSA: RefCell<(Vec<u8>, String)> = RefCell::default();
}

fn formato_rtf() -> u32 {
    unsafe { RegisterClipboardFormatW(w!("Rich Text Format")) }
}
const TEXTO: u32 = 13; // CF_UNICODETEXT

struct Aberta;
impl Aberta {
    fn nova(h: Option<HWND>) -> Option<Aberta> {
        // Outro programa pode estar com ela aberta por um instante.
        for _ in 0..8 {
            if unsafe { OpenClipboard(h) }.is_ok() {
                return Some(Aberta);
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        None
    }
    fn le(&self, f: u32) -> Option<Vec<u8>> {
        unsafe {
            let h = HGLOBAL(GetClipboardData(f).ok()?.0);
            let (p, n) = (GlobalLock(h) as *const u8, GlobalSize(h));
            if p.is_null() {
                return None;
            }
            // SAFETY: o Windows garante `n` bytes enquanto a área está aberta e travada.
            let v = std::slice::from_raw_parts(p, n).to_vec();
            let _ = GlobalUnlock(h);
            Some(v)
        }
    }
    fn poe(&self, f: u32, b: &[u8]) -> bool {
        unsafe {
            let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, b.len()) else { return false };
            let p = GlobalLock(h) as *mut u8;
            if p.is_null() {
                let _ = GlobalFree(Some(h));
                return false;
            }
            std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
            let _ = GlobalUnlock(h);
            // Aceito, o bloco passa a ser do Windows.
            if SetClipboardData(f, Some(HANDLE(h.0))).is_err() {
                let _ = GlobalFree(Some(h));
                return false;
            }
            true
        }
    }
}
impl Drop for Aberta {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

pub fn copia(w: &slint::Window, rtf: &[u8], txt: &str) -> Result<(), String> {
    if protegido() {
        NOSSA.with(|n| *n.borrow_mut() = (rtf.to_vec(), txt.to_string()));
        return Ok(());
    }
    let ruim = || "A área de transferência está ocupada por outro programa.".to_string();
    let a = Aberta::nova(hwnd(w)).ok_or_else(ruim)?;
    let t = txt.replace("\r\n", "\n").replace(['\r', '\n'], "\r\n");
    let t: Vec<u8> = t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    let ok = unsafe { EmptyClipboard() }.is_ok() && a.poe(TEXTO, &t) && a.poe(formato_rtf(), &[rtf, &[0]].concat());
    if ok { Ok(()) } else { Err(ruim()) }
}

pub fn cola(w: &slint::Window, so_texto: bool) -> Option<Colado> {
    if protegido() {
        return NOSSA.with(|n| {
            let (r, t) = &*n.borrow();
            (!t.is_empty() || !r.is_empty()).then(|| if so_texto || r.is_empty() { Colado::Texto(t.clone()) } else { Colado::Rtf(r.clone()) })
        });
    }
    {
        let a = Aberta::nova(hwnd(w))?;
        if let Some(r) = a.le(formato_rtf()).filter(|r| !so_texto && crate::rtf::parece_rtf(r)) {
            return Some(Colado::Rtf(r));
        }
        if let Some(t) = a.le(TEXTO) {
            let u: Vec<u16> = t.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
            return Some(Colado::Texto(String::from_utf16_lossy(&u)));
        }
    }
    if so_texto {
        return None;
    }
    let i = arboard::Clipboard::new().and_then(|mut c| c.get_image()).ok()?;
    let m = image::RgbaImage::from_raw(i.width as u32, i.height as u32, i.bytes.into_owned())?;
    let mut v = std::io::Cursor::new(vec![]);
    m.write_to(&mut v, image::ImageFormat::Png).ok()?;
    Some(Colado::Imagem(v.into_inner()))
}

// ------------------------------------------------------------ fontes

/// Nomes das fontes do Windows, em ordem, sem as verticais (`@`).
pub fn fontes() -> Vec<String> {
    unsafe extern "system" fn junta(f: *const LOGFONTW, _: *const TEXTMETRICW, _: u32, d: LPARAM) -> i32 {
        unsafe {
            // SAFETY: `d` é o conjunto abaixo, vivo durante a chamada.
            let v = &mut *(d.0 as *mut BTreeSet<(String, String)>);
            let n = &(*f).lfFaceName;
            let n = String::from_utf16_lossy(&n[..n.iter().position(|c| *c == 0).unwrap_or(n.len())]);
            if !n.starts_with('@') && !n.is_empty() {
                v.insert((n.to_lowercase(), n));
            }
        }
        1
    }
    let mut v: BTreeSet<(String, String)> = BTreeSet::new();
    unsafe {
        let dc = CreateCompatibleDC(None);
        let l = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
        EnumFontFamiliesExW(dc, &l, Some(junta), LPARAM(&mut v as *mut _ as isize), 0);
        let _ = DeleteDC(dc);
    }
    v.into_iter().map(|(_, n)| n).collect()
}

// ------------------------------------------------------------ impressão

fn libera(pd: &PRINTDLGW) {
    unsafe {
        if !pd.hDC.is_invalid() {
            let _ = DeleteDC(pd.hDC);
        }
        for h in [pd.hDevMode, pd.hDevNames] {
            if !h.is_invalid() {
                let _ = GlobalFree(Some(h));
            }
        }
    }
}

/// Mostra o diálogo do Windows (ou usa a impressora padrão, `direto`) e imprime.
/// `Ok(false)` = cancelado.
pub fn imprime(w: &slint::Window, p: &Paginador, papel: &Papel, titulo: &str, direto: bool) -> Result<bool, String> {
    if protegido() {
        return Err("No modo de teste nada é impresso.".into());
    }
    unsafe {
        let mut pd = PRINTDLGW { lStructSize: size_of::<PRINTDLGW>() as u32, Flags: PD_RETURNDEFAULT, ..Default::default() };
        if PrintDlgW(&mut pd).as_bool() && !pd.hDevMode.is_invalid() {
            let m = GlobalLock(pd.hDevMode) as *mut DEVMODEW;
            if !m.is_null() {
                (*m).dmFields |= DM_ORIENTATION;
                (*m).Anonymous1.Anonymous1.dmOrientation = if papel.w > papel.h { 2 } else { 1 };
                let _ = GlobalUnlock(pd.hDevMode);
            }
        }
        pd.hwndOwner = hwnd(w).unwrap_or_default();
        pd.nMinPage = 1;
        pd.nMaxPage = 9999;
        pd.nFromPage = 1;
        pd.nToPage = 1;
        pd.nCopies = 1;
        pd.Flags = PD_RETURNDC | PD_NOSELECTION | PD_USEDEVMODECOPIESANDCOLLATE;
        if direto {
            pd.hDevMode = HGLOBAL::default();
            pd.hDevNames = HGLOBAL::default();
            pd.Flags = PD_RETURNDC | PD_RETURNDEFAULT;
        }
        if !PrintDlgW(&mut pd).as_bool() {
            let e = CommDlgExtendedError();
            libera(&pd);
            return if e.0 == 0 { Ok(false) } else { Err(format!("A impressora não respondeu (código {:#x}).", e.0)) };
        }
        let faixa = pd.Flags.contains(PD_PAGENUMS).then_some((pd.nFromPage as usize, pd.nToPage as usize));
        let r = p.imprime(pd.hDC, titulo, |n| faixa.is_none_or(|(a, b)| (a..=b).contains(&n)));
        libera(&pd);
        r.map(|_| true)
    }
}

// ------------------------------------------------------------ links e arquivos arrastados

/// Só endereços da web e de e-mail; o resto nunca é aberto.
pub fn link_ok(u: &str) -> bool {
    let m = u.trim().to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|p| m.starts_with(p) && m.len() > p.len()) && !u.contains(|c: char| c.is_control() || c == '"')
}
pub fn abre_link(u: &str) -> Result<(), String> {
    if !link_ok(u) {
        return Err("Este link não é um endereço da web nem de e-mail, então não foi aberto.".into());
    }
    if protegido() {
        return Ok(());
    }
    let u = HSTRING::from(u.trim());
    let r = unsafe { ShellExecuteW(None, w!("open"), &u, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if r.0 as usize > 32 { Ok(()) } else { Err("O Windows não abriu o link.".into()) }
}

type Soltou = Box<dyn Fn(PathBuf)>;

/// O Slint não repassa arquivos arrastados, então a janela recebe `WM_DROPFILES` do Windows.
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
        // O winit registra o próprio alvo, que ganharia do WM_DROPFILES e ignoraria o arquivo.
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
    fn links_perigosos_nao_abrem() {
        assert!(link_ok("https://exemplo.com") && link_ok("mailto:a@b.c"));
        for u in ["file:///c:/x.exe", "javascript:alert(1)", "c:\\windows\\notepad.exe", "https://", "ms-settings:", "http://a\n"] {
            assert!(!link_ok(u), "{u}");
        }
    }

    #[test]
    fn lista_as_fontes() {
        let v = fontes();
        assert!(v.len() > 10 && v.iter().any(|f| f == "Arial") && !v.iter().any(|f| f.starts_with('@')));
    }
}
